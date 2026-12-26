/**
 * Character animation state machine for Kiro:
 * - State classes (run-in, sit, whine, puppy-eyes, play-dead, drinking, zoomies, run-out)
 * - Smooth cursor-following eyes (global OS cursor via Rust + local mousemove fallback)
 * - Natural randomized blinking & occasional curious head tilt
 * - Spawned SVG hearts & zoomies sparkles
 */
window.KiroCharacter = (() => {
  const STATES = [
    "state-hidden",
    "state-run-in",
    "state-sit",
    "state-whine",
    "state-puppy-eyes",
    "state-play-dead",
    "state-drinking",
    "state-zoomies",
    "state-run-out",
  ];

  const SVG_NS = "http://www.w3.org/2000/svg";

  let wrapper;
  let pupilL;
  let pupilR;
  let fxFront;
  let fxBack;
  let bottleWater;

  let currentState = "hidden";
  let targetEyeX = 0;
  let targetEyeY = 0;
  let curEyeX = 0;
  let curEyeY = 0;

  let blinkTimer = null;
  let tiltTimer = null;
  let sparkleTimer = null;
  let petTimer = null;
  let bounceTimer = null;
  let barkTimer = null;
  let cursorPollTimer = null;
  let rafId = null;

  function init(elements, getGlobalCursorOffset) {
    wrapper = elements.wrapper;
    pupilL = document.getElementById("pupil-left");
    pupilR = document.getElementById("pupil-right");
    fxFront = document.getElementById("fx-front");
    fxBack = document.getElementById("fx-back");
    bottleWater = document.getElementById("bottle-water");

    // Local cursor fallback (great on Wayland or when hovering directly)
    window.addEventListener("mousemove", (e) => {
      const rect = wrapper.getBoundingClientRect();
      const cx = rect.left + rect.width * 0.5;
      const cy = rect.top + rect.height * 0.4;
      setEyeTarget(e.clientX - cx, e.clientY - cy);
    });

    // Global OS cursor tracking while Kiro is visible
    if (getGlobalCursorOffset) {
      cursorPollTimer = setInterval(async () => {
        if (currentState === "play-dead" || currentState === "hidden") return;
        const offset = await getGlobalCursorOffset();
        if (offset && Array.isArray(offset)) {
          setEyeTarget(offset[0], offset[1]);
        }
      }, 75);
    }

    scheduleBlink();
    scheduleHeadTilt();
    startEyeLoop();
  }

  function setEyeTarget(dx, dy) {
    const dist = Math.hypot(dx, dy) || 1;
    const maxShift = 3.2;
    const strength = Math.min(1, dist / 260);
    targetEyeX = (dx / dist) * maxShift * strength;
    targetEyeY = (dy / dist) * maxShift * strength;
  }

  function startEyeLoop() {
    const tick = () => {
      curEyeX += (targetEyeX - curEyeX) * 0.16;
      curEyeY += (targetEyeY - curEyeY) * 0.16;
      const tx = `translate(${curEyeX.toFixed(2)}, ${curEyeY.toFixed(2)})`;
      pupilL.setAttribute("transform", tx);
      pupilR.setAttribute("transform", tx);
      rafId = requestAnimationFrame(tick);
    };
    rafId = requestAnimationFrame(tick);
  }

  function setState(nextState) {
    currentState = nextState;
    STATES.forEach((cls) => wrapper.classList.remove(cls));
    wrapper.classList.add(`state-${nextState}`);

    if (nextState === "run-in" || nextState === "sit") {
      bottleWater.style.transform = "";
    }

    if (nextState === "zoomies") {
      startSparkles();
    } else {
      stopSparkles();
    }

    if (nextState !== "sit" && nextState !== "puppy-eyes") {
      wrapper.classList.remove("is-tilting");
    }
  }

  function getState() {
    return currentState;
  }

  function scheduleBlink() {
    const delay = 2200 + Math.random() * 3400;
    blinkTimer = setTimeout(() => {
      if (
        currentState === "sit" ||
        currentState === "whine" ||
        currentState === "puppy-eyes"
      ) {
        wrapper.classList.add("is-blinking");
        setTimeout(() => {
          wrapper.classList.remove("is-blinking");
          // Occasional double blink
          if (Math.random() < 0.25) {
            setTimeout(() => {
              wrapper.classList.add("is-blinking");
              setTimeout(() => wrapper.classList.remove("is-blinking"), 110);
            }, 130);
          }
        }, 120);
      }
      scheduleBlink();
    }, delay);
  }

  function scheduleHeadTilt() {
    const delay = 4200 + Math.random() * 4800;
    tiltTimer = setTimeout(() => {
      if (currentState === "sit") {
        wrapper.classList.add("is-tilting");
        setTimeout(() => wrapper.classList.remove("is-tilting"), 1500);
      }
      scheduleHeadTilt();
    }, delay);
  }

  function spawnHeart(offsetX = 0) {
    const g = document.createElementNS(SVG_NS, "g");
    g.setAttribute("class", "fx-pop");
    const x = 110 + offsetX + (Math.random() * 34 - 17);
    const y = 52 + Math.random() * 14;
    const p = document.createElementNS(SVG_NS, "path");
    p.setAttribute(
      "d",
      `M${x} ${y} C${x - 7} ${y - 8} ${x - 12} ${y + 2} ${x} ${y + 9} C${x + 12} ${y + 2} ${x + 7} ${y - 8} ${x} ${y} Z`
    );
    p.setAttribute("fill", Math.random() < 0.5 ? "#FB7185" : "#FF9AA2");
    g.appendChild(p);
    fxFront.appendChild(g);
    setTimeout(() => g.remove(), 1000);
  }

  function spawnSparkle() {
    const g = document.createElementNS(SVG_NS, "g");
    g.setAttribute("class", "fx-pop");
    const x = 44 + Math.random() * 132;
    const y = 42 + Math.random() * 88;
    const s = 6 + Math.random() * 5;
    const p = document.createElementNS(SVG_NS, "path");
    p.setAttribute(
      "d",
      `M${x} ${y - s} L${x + s * 0.28} ${y - s * 0.28} L${x + s} ${y} L${x + s * 0.28} ${y + s * 0.28} L${x} ${y + s} L${x - s * 0.28} ${y + s * 0.28} L${x - s} ${y} L${x - s * 0.28} ${y - s * 0.28} Z`
    );
    p.setAttribute("fill", Math.random() < 0.5 ? "#38BDF8" : "#FACC15");
    g.appendChild(p);
    fxBack.appendChild(g);
    setTimeout(() => g.remove(), 1000);
  }

  function startSparkles() {
    stopSparkles();
    spawnSparkle();
    sparkleTimer = setInterval(spawnSparkle, 220);
  }

  function stopSparkles() {
    if (sparkleTimer) {
      clearInterval(sparkleTimer);
      sparkleTimer = null;
    }
  }

  function triggerPet() {
    clearTimeout(petTimer);
    wrapper.classList.remove("is-petting");
    void wrapper.offsetWidth; // Restart animation cleanly
    wrapper.classList.add("is-petting");
    spawnHeart(-14);
    setTimeout(() => spawnHeart(16), 90);
    petTimer = setTimeout(() => wrapper.classList.remove("is-petting"), 520);
  }

  function triggerBarkBurst() {
    clearTimeout(barkTimer);
    wrapper.classList.remove("is-barking");
    void wrapper.offsetWidth;
    wrapper.classList.add("is-barking");
    barkTimer = setTimeout(() => wrapper.classList.remove("is-barking"), 900);
  }

  function triggerBounce() {
    clearTimeout(bounceTimer);
    wrapper.classList.remove("is-bouncing");
    void wrapper.offsetWidth;
    wrapper.classList.add("is-bouncing");
    bounceTimer = setTimeout(() => wrapper.classList.remove("is-bouncing"), 600);
  }

  function setDragging(active) {
    wrapper.classList.toggle("is-dragging", active);
  }

  function destroy() {
    clearTimeout(blinkTimer);
    clearTimeout(tiltTimer);
    clearTimeout(petTimer);
    clearTimeout(bounceTimer);
    clearTimeout(barkTimer);
    stopSparkles();
    if (cursorPollTimer) clearInterval(cursorPollTimer);
    if (rafId) cancelAnimationFrame(rafId);
  }

  return {
    init,
    setState,
    getState,
    triggerPet,
    triggerBarkBurst,
    triggerBounce,
    setDragging,
    spawnSparkle,
    destroy,
  };
})();
