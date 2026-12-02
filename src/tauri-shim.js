/* Bridges the Nook web app to the desktop shell:
   - external links / window.open open in the default browser
   - blob downloads (backup export) open a native "Save as" dialog */
(function () {
  var T = window.__TAURI__;
  if (!T || !T.core) return;
  var invoke = T.core.invoke;

  function openExternal(url) {
    invoke('open_external', { url: String(url) }).catch(console.error);
  }

  document.addEventListener('click', function (e) {
    var a = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    if (!a || a.hasAttribute('download')) return;
    if (/^(https?:|mailto:)/i.test(a.href)) {
      e.preventDefault();
      openExternal(a.href);
    }
  }, true);

  window.open = function (u) {
    if (u) openExternal(new URL(u, location.href).href);
    return null;
  };

  var nativeClick = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    if (this.hasAttribute('download') && /^blob:/i.test(this.href)) {
      var name = this.getAttribute('download') || 'download';
      fetch(this.href)
        .then(function (r) { return r.blob(); })
        .then(function (b) {
          return new Promise(function (res, rej) {
            var fr = new FileReader();
            fr.onload = function () { res(String(fr.result).split(',')[1]); };
            fr.onerror = rej;
            fr.readAsDataURL(b);
          });
        })
        .then(function (data) { return invoke('save_file', { fileName: name, dataBase64: data }); })
        .catch(console.error);
      return;
    }
    return nativeClick.call(this);
  };
})();
