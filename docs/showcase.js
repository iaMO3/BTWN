const root = document.documentElement;
const tabs = Array.from(document.querySelectorAll('[role="tab"]'));
const tabList = tabs[0].parentElement;
const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
const stage = document.querySelector('.art-stage');
const productScene = document.querySelector('.product-scene');
const features = Array.from(document.querySelectorAll('.feature'));
const revealItems = Array.from(document.querySelectorAll('[data-reveal]'));
const motionButton = document.querySelector('.motion');
const demo = document.querySelector('.demo');
const demoButtons = Array.from(demo.querySelectorAll('.demo-toggle'));
const stopButtons = Array.from(demo.querySelectorAll('.demo-stop'));
const demoStatus = document.querySelector('#demo-status');
const phases = Array.from(demo.querySelectorAll('.demo-phase'));
const percentages = Array.from(demo.querySelectorAll('.percent'));
const meters = Array.from(demo.querySelectorAll('progress'));
const duration = 14000;
const demoStates = {
  ready: { status: 'Ready to sync', label: 'Start sync', icon: '#sync', phases: ['Ready', 'Ready'] },
  running: { status: 'Transfer in progress', label: 'Pause sync', icon: '#pause', phases: ['Sending', 'Receiving'] },
  paused: { status: 'Sync paused on both PCs', label: 'Resume sync', icon: '#play', phases: ['Paused', 'Paused'] },
  stopped: { status: 'Sync stopped', label: 'Start sync', icon: '#sync', phases: ['Stopped', 'Stopped'] },
  done: { status: 'Both PCs confirmed', label: 'Start sync', icon: '#sync', phases: ['Confirmed', 'Verified'] }
};

let accumulated = 0;
let started = null;
let frame = 0;
let lastValue = -1;
let motionPaused = reduced.matches;
try { motionPaused ||= localStorage.getItem('btwn-site-motion') === 'paused'; } catch { /* Storage is optional. */ }

function updateMotion() {
  const paused = motionPaused || reduced.matches;
  root.dataset.motion = paused ? 'off' : 'on';
  motionButton.hidden = reduced.matches;
  const label = paused ? 'Resume visual motion' : 'Pause visual motion';
  motionButton.setAttribute('aria-label', label);
  motionButton.title = label;
  motionButton.querySelector('use').setAttribute('href', paused ? '#play' : '#pause');
  if (paused) {
    clearTilt();
    clearSceneTilt();
    revealItems.forEach(item => item.classList.add('is-revealed'));
  }
}
function clearTilt() {
  stage.style.removeProperty('--tilt-x');
  stage.style.removeProperty('--tilt-y');
}
motionButton.addEventListener('click', () => {
  motionPaused = !motionPaused;
  try { localStorage.setItem('btwn-site-motion', motionPaused ? 'paused' : 'on'); } catch { /* Optional. */ }
  updateMotion();
});
reduced.addEventListener('change', updateMotion);
stage.addEventListener('pointermove', event => {
  if (root.dataset.motion === 'off' || event.pointerType !== 'mouse') return;
  const bounds = stage.getBoundingClientRect();
  stage.style.setProperty('--tilt-x', ((event.clientX - bounds.left) / bounds.width * 14 - 7) + 'px');
  stage.style.setProperty('--tilt-y', ((event.clientY - bounds.top) / bounds.height * 10 - 5) + 'px');
});
stage.addEventListener('pointerleave', clearTilt);

function clearSceneTilt() {
  productScene.style.removeProperty('--scene-x');
  productScene.style.removeProperty('--scene-y');
}
productScene.addEventListener('pointermove', event => {
  if (root.dataset.motion === 'off' || event.pointerType !== 'mouse') return;
  const bounds = productScene.getBoundingClientRect();
  productScene.style.setProperty('--scene-x', ((event.clientX - bounds.left) / bounds.width - .5) * 14 + 'px');
  productScene.style.setProperty('--scene-y', ((event.clientY - bounds.top) / bounds.height - .5) * 12 + 'px');
});
productScene.addEventListener('pointerleave', clearSceneTilt);

features.forEach(feature => {
  feature.addEventListener('pointermove', event => {
    if (root.dataset.motion === 'off' || event.pointerType !== 'mouse') return;
    const bounds = feature.getBoundingClientRect();
    feature.style.setProperty('--spot-x', event.clientX - bounds.left + 'px');
    feature.style.setProperty('--spot-y', event.clientY - bounds.top + 'px');
  });
  feature.addEventListener('pointerleave', () => {
    feature.style.removeProperty('--spot-x');
    feature.style.removeProperty('--spot-y');
  });
});

function initializeReveal() {
  if (!('IntersectionObserver' in window) || root.dataset.motion === 'off') return;
  const observer = new IntersectionObserver(entries => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      entry.target.classList.add('is-revealed');
      observer.unobserve(entry.target);
    }
  }, { threshold: .05, rootMargin: '0px 0px 160px 0px' });
  revealItems.forEach(item => observer.observe(item));
  root.classList.add('reveal-ready');
}

function paintDemo(value) {
  if (value === lastValue) return;
  lastValue = value;
  for (const meter of meters) meter.value = value;
  for (const label of percentages) label.textContent = value + '%';
}
function setDemoState(state) {
  const next = demoStates[state];
  const canStop = state === 'running' || state === 'paused';
  demo.dataset.state = state;
  demoStatus.textContent = next.status;
  demoButtons.forEach((button, index) => {
    button.querySelector('span').textContent = next.label;
    button.querySelector('use').setAttribute('href', next.icon);
    phases[index].textContent = next.phases[index];
    if (!canStop && document.activeElement === stopButtons[index]) button.focus();
    stopButtons[index].hidden = !canStop;
  });
}
function tick(now) {
  if (started === null) return;
  const elapsed = Math.min(duration, accumulated + now - started);
  paintDemo(Math.floor(elapsed / duration * 100));
  if (elapsed < duration) {
    frame = window.requestAnimationFrame(tick);
    return;
  }
  started = null;
  accumulated = duration;
  setDemoState('done');
}
function pauseDemo() {
  if (started === null) return;
  accumulated = Math.min(duration, accumulated + performance.now() - started);
  cancelAnimationFrame(frame);
  started = null;
  paintDemo(Math.floor(accumulated / duration * 100));
  setDemoState(accumulated >= duration ? 'done' : 'paused');
}
function toggleDemo() {
  if (started !== null) { pauseDemo(); return; }
  if (accumulated >= duration) accumulated = 0;
  started = performance.now();
  setDemoState('running');
  tick(started);
}
function stopDemo() {
  cancelAnimationFrame(frame);
  started = null;
  accumulated = 0;
  paintDemo(0);
  setDemoState('stopped');
}
demoButtons.forEach(button => button.addEventListener('click', toggleDemo));
stopButtons.forEach(button => button.addEventListener('click', stopDemo));
document.addEventListener('visibilitychange', () => { if (document.hidden) pauseDemo(); });

function selectTab(tab, focus = false) {
  for (const candidate of tabs) {
    const selected = candidate === tab;
    candidate.setAttribute('aria-selected', String(selected));
    candidate.tabIndex = selected ? 0 : -1;
    document.getElementById(candidate.getAttribute('aria-controls')).hidden = !selected;
  }
  if (tab.id !== 'tab-transfer') pauseDemo();
  if (focus) tab.focus();
}
tabs.forEach((tab, index) => {
  tab.addEventListener('click', () => selectTab(tab));
  tab.addEventListener('keydown', event => {
    const next = 'ArrowRight';
    const previous = 'ArrowLeft';
    const targets = { [next]: (index + 1) % tabs.length, [previous]: (index + tabs.length - 1) % tabs.length, Home: 0, End: tabs.length - 1 };
    if (!(event.key in targets)) return;
    event.preventDefault();
    selectTab(tabs[targets[event.key]], true);
  });
});
document.querySelectorAll('.preview-link[data-tab]').forEach(link => {
  link.addEventListener('click', event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    const target = tabs.find(tab => tab.id === link.dataset.tab);
    if (!target) return;
    event.preventDefault();
    selectTab(target);
    target.focus({ preventScroll: true });
    document.querySelector('#product').scrollIntoView({ behavior: root.dataset.motion === 'off' ? 'auto' : 'smooth' });
  });
});
tabList.setAttribute('aria-orientation', 'horizontal');
selectTab(tabs[0]);
updateMotion();
root.classList.add('enhanced');
initializeReveal();
