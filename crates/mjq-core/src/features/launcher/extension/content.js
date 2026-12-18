// Touche Accueil (ou BrowserHome / F1) : demande la fermeture de la fenêtre.
// « Home » seul reste utilisable dans un champ de saisie (début de ligne).
const HOME_KEYS = new Set(['BrowserHome', 'F1', 'Home']);

function isEditable(el) {
  return !!el && (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName));
}

window.addEventListener(
  'keydown',
  (event) => {
    if (!HOME_KEYS.has(event.key)) return;
    if (event.key === 'Home' && isEditable(document.activeElement)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    chrome.runtime.sendMessage({ type: 'mjqbe-home' });
  },
  true,
);
