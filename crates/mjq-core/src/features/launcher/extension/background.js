// Fermer la dernière fenêtre arrête Chromium : MJQbe reprend alors la main.
chrome.runtime.onMessage.addListener((message, sender) => {
  if (message?.type === 'mjqbe-home' && sender.tab) {
    chrome.windows.remove(sender.tab.windowId);
  }
});
