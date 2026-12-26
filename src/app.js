(() => {
  const invoke = window.__TAURI__.core.invoke;
  const listen = window.__TAURI__.event.listen;

  const bubble = document.getElementById("speech-bubble");
  const bubbleText = document.getElementById("bubble-text");
  const statGlasses = document.getElementById("stat-glasses");
  const wrapper = document.getElementById("kiro-wrapper");
  const controls = document.getElementById("controls");
  const btnDrank = document.getElementById("btn-drank");
  const btnSnooze = document.getElementById("btn-snooze");

  const ESCALATE_WHINE_MS = 5000;
  const ESCALATE_PUPPY_EYES_MS = 10000;
  const ESCALATE_PLAY_DEAD_MS = 20000;

  let escalationTimers = [];
  let actionInProgress = false;
  let dragInfo = null;
  let pendingDragFrame = null;
  let pendingDragCoords = null;

  function updateStats(glasses) {
    statGlasses.textContent = `${glasses} today`;
  }

  function setBubbleMessage(text) {
    bubbleText.textContent = text;
  }

  function clearEscalation() {
    escalationTimers.forEach((id) => clearTimeout(id));
    escalationTimers = [];
  }

  function scheduleEscalation() {
    clearEscalation();

    // 1 minute ignored: Kiro whines softly
    escalationTimers.push(
      setTimeout(() => {
        if (actionInProgress) return;
        KiroCharacter.setState("whine");
        setBubbleMessage("Psst... time for a quick sip?");
        KiroAudio.playWhine();
      }, ESCALATE_WHINE_MS)
    );

    // 2 minutes ignored: watery puppy eyes + double bark
    escalationTimers.push(
      setTimeout(() => {
        if (actionInProgress) return;
        KiroCharacter.setState("puppy-eyes");
        setBubbleMessage("Woof! Pretty please, one glass?");
        KiroCharacter.triggerBarkBurst();
        KiroAudio.playBark(true);
      }, ESCALATE_PUPPY_EYES_MS)
    );

    // 3 minutes ignored: dramatic play dead
    escalationTimers.push(
      setTimeout(() => {
        if (actionInProgress) return;
        KiroCharacter.setState("play-dead");
        setBubbleMessage("Tell my water bowl I loved it...");
        KiroAudio.playPlayDead();
      }, ESCALATE_PLAY_DEAD_MS)
    );
  }

  function startEntrance() {
    clearEscalation();
    actionInProgress = false;
    btnDrank.disabled = false;
    btnSnooze.disabled = false;

    bubble.classList.add("bubble-hidden");
    controls.classList.add("controls-hidden");
    setBubbleMessage("Time for a water break!");

    KiroCharacter.setState("run-in");

    const sitTimer = setTimeout(() => {
      if (actionInProgress) return;
      KiroCharacter.setState("sit");
      bubble.classList.remove("bubble-hidden");
      controls.classList.remove("controls-hidden");
      KiroAudio.playBark(false);
      KiroCharacter.triggerBarkBurst();
      scheduleEscalation();
    }, 920);

    escalationTimers.push(sitTimer);
  }

  async function handleDrank() {
    if (actionInProgress) return;
    actionInProgress = true;
    clearEscalation();
    KiroAudio.unlock();
    btnDrank.disabled = true;
    btnSnooze.disabled = true;

    const wasPlayingDead = KiroCharacter.getState() === "play-dead";
    let stats = { today_glasses: 0 };
    try {
      stats = await invoke("record_drink");
      updateStats(stats.today_glasses);
    } catch (err) {
      console.error("[Kiro] record_drink failed:", err);
    }

    // Revive smoothly and drink water
    setBubbleMessage(wasPlayingDead ? "Back from the dead! Gulp gulp!" : "Glug, glug, glug... refreshing!");
    KiroCharacter.setState("drinking");
    KiroAudio.playDrink();

    setTimeout(() => {
      // Celebrate with happy zoomies
      KiroCharacter.setState("zoomies");
      setBubbleMessage(`Woohoo! ${stats.today_glasses} today!`);
      KiroAudio.playZoomies();
    }, 1350);

    setTimeout(() => {
      bubble.classList.add("bubble-hidden");
      controls.classList.add("controls-hidden");
      KiroCharacter.setState("run-out");
    }, 3600);

    setTimeout(() => {
      KiroCharacter.destroy();
      invoke("dismiss_reminder").catch(() => {});
    }, 4350);
  }

  async function handleSnooze() {
    if (actionInProgress) return;
    actionInProgress = true;
    clearEscalation();
    KiroAudio.unlock();
    btnDrank.disabled = true;
    btnSnooze.disabled = true;

    try {
      await invoke("snooze_reminder");
    } catch (err) {
      console.error("[Kiro] snooze_reminder failed:", err);
    }

    setBubbleMessage("Okay! I'll check back in 5 min.");
    KiroAudio.playSnooze();

    setTimeout(() => {
      bubble.classList.add("bubble-hidden");
      controls.classList.add("controls-hidden");
      KiroCharacter.setState("run-out");
    }, 520);

    setTimeout(() => {
      KiroCharacter.destroy();
      invoke("dismiss_reminder").catch(() => {});
    }, 1250);
  }

  // Click to pet, drag to move across desktop, release to bounce
  function setupInteractions() {
    wrapper.addEventListener("pointerdown", async (e) => {
      if (e.button !== 0) return;
      KiroAudio.unlock();
      wrapper.setPointerCapture(e.pointerId);

      const startPos = {
        pointerId: e.pointerId,
        startScreenX: e.screenX,
        startScreenY: e.screenY,
        winX: 0,
        winY: 0,
        moved: false,
        ready: false,
      };
      dragInfo = startPos;

      try {
        const pos = await invoke("get_reminder_position");
        if (dragInfo === startPos && Array.isArray(pos)) {
          startPos.winX = pos[0];
          startPos.winY = pos[1];
          startPos.ready = true;
        }
      } catch {
        // Leave ready=false if platform blocks outer_position()
      }
    });

    wrapper.addEventListener("pointermove", (e) => {
      if (!dragInfo || dragInfo.pointerId !== e.pointerId) return;
      const dx = e.screenX - dragInfo.startScreenX;
      const dy = e.screenY - dragInfo.startScreenY;

      if (!dragInfo.moved && Math.hypot(dx, dy) > 5) {
        dragInfo.moved = true;
        KiroCharacter.setDragging(true);
      }

      if (dragInfo.moved && dragInfo.ready) {
        pendingDragCoords = {
          x: dragInfo.winX + dx,
          y: dragInfo.winY + dy,
        };
        if (!pendingDragFrame) {
          pendingDragFrame = requestAnimationFrame(() => {
            pendingDragFrame = null;
            if (pendingDragCoords) {
              invoke("move_reminder_window", pendingDragCoords).catch(() => {});
            }
          });
        }
      }
    });

    const endPointer = (e) => {
      if (!dragInfo || dragInfo.pointerId !== e.pointerId) return;
      const wasDragged = dragInfo.moved;
      dragInfo = null;
      pendingDragCoords = null;
      if (pendingDragFrame) {
        cancelAnimationFrame(pendingDragFrame);
        pendingDragFrame = null;
      }

      try {
        wrapper.releasePointerCapture(e.pointerId);
      } catch {
        // Ignore if already released
      }

      if (wasDragged) {
        KiroCharacter.setDragging(false);
        KiroCharacter.triggerBounce();
        KiroAudio.playBounce();
      } else {
        KiroCharacter.triggerPet();
        KiroAudio.playSqueak();
      }
    };

    wrapper.addEventListener("pointerup", endPointer);
    wrapper.addEventListener("pointercancel", endPointer);

    // Keyboard pet support
    wrapper.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        KiroAudio.unlock();
        KiroCharacter.triggerPet();
        KiroAudio.playSqueak();
      }
    });

    btnDrank.addEventListener("click", handleDrank);
    btnSnooze.addEventListener("click", handleSnooze);
  }

  async function boot() {
    KiroCharacter.init({ wrapper }, () =>
      invoke("get_cursor_offset").catch(() => null)
    );
    setupInteractions();

    try {
      const state = await invoke("get_initial_state");
      KiroAudio.setMuted(state.muted);
      updateStats(state.today_glasses);
    } catch (err) {
      console.error("[Kiro] get_initial_state failed:", err);
    }

    await listen("kiro:mute-changed", (event) => {
      KiroAudio.setMuted(Boolean(event.payload));
    });

    await listen("kiro:restart", () => {
      startEntrance();
    });

    startEntrance();
  }

  window.addEventListener("DOMContentLoaded", boot);
})();