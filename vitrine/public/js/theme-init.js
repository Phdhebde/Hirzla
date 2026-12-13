// Runs before the first paint (render-blocking, external file: no inline script under the
// CSP). Applies the theme chosen with the switch, the only value this site stores
// (localStorage key "hirzla-theme"; see /confidentialite/). No choice = follow the system.
(function () {
  var d = document.documentElement;
  d.classList.add('js');
  try {
    var t = localStorage.getItem('hirzla-theme');
    if (t === 'light' || t === 'dark') d.setAttribute('data-theme', t);
  } catch (e) { /* storage disabled: follow the system */ }
})();
