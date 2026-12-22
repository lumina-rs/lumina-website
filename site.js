(function () {
  "use strict";

  function getStoredTheme() {
    try {
      var stored = localStorage.getItem("lumina-theme");
      if (stored === "light" || stored === "dark") return stored;
    } catch (e) {}
    return null;
  }

  function getEffectiveTheme() {
    var stored = getStoredTheme();
    if (stored) return stored;
    return matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }

  function postThemeToIframe(iframe, theme) {
    if (iframe && iframe.contentWindow) {
      try {
        iframe.contentWindow.postMessage({ type: "lumina-theme", scheme: theme }, "*");
      } catch (e) {}
    }
  }

  function syncThemeIframes(theme) {
    var iframes = document.querySelectorAll("iframe[data-theme-iframe]");
    for (var i = 0; i < iframes.length; i++) {
      postThemeToIframe(iframes[i], theme);
    }
  }

  function applyTheme(theme) {
    document.documentElement.setAttribute("data-theme", theme);
    syncThemeIframes(theme);
  }

  function toggleTheme() {
    var next = getEffectiveTheme() === "dark" ? "light" : "dark";
    try {
      localStorage.setItem("lumina-theme", next);
    } catch (e) {}
    applyTheme(next);
  }

  function toggleMobileMenu(btn) {
    var menu = document.getElementById("mobile-menu");
    if (!menu) return;
    var isOpen = menu.classList.toggle("open");
    if (btn) btn.setAttribute("aria-expanded", String(isOpen));
  }

  function closeMobileMenu() {
    var menu = document.getElementById("mobile-menu");
    var btn = document.querySelector(".mobile-menu-toggle");
    if (menu) menu.classList.remove("open");
    if (btn) btn.setAttribute("aria-expanded", "false");
  }

  function toggleDocsSidebar(btn) {
    var sidebar = document.getElementById("docs-sidebar");
    if (!sidebar) return;
    var isOpen = sidebar.classList.toggle("open");
    if (btn) btn.setAttribute("aria-expanded", String(isOpen));
  }

  function closeDocsSidebar() {
    var sidebar = document.getElementById("docs-sidebar");
    var btn = document.querySelector(".docs-sidebar-toggle");
    if (sidebar) sidebar.classList.remove("open");
    if (btn) btn.setAttribute("aria-expanded", "false");
  }

  function copyText(text, btn) {
    if (!navigator.clipboard) return;
    navigator.clipboard.writeText(text).then(function () {
      if (!btn) return;
      var prev = btn.textContent;
      btn.textContent = "Copied";
      setTimeout(function () {
        btn.textContent = prev;
      }, 1600);
    });
  }

  window.getEffectiveTheme = getEffectiveTheme;
  window.applyTheme = applyTheme;
  window.toggleTheme = toggleTheme;
  window.toggleMobileMenu = toggleMobileMenu;
  window.closeMobileMenu = closeMobileMenu;
  window.toggleDocsSidebar = toggleDocsSidebar;
  window.closeDocsSidebar = closeDocsSidebar;
  window.copyText = copyText;

  var themeIframes = document.querySelectorAll("iframe[data-theme-iframe]");
  if (themeIframes.length) {
    for (var i = 0; i < themeIframes.length; i++) {
      (function (iframe) {
        iframe.addEventListener("load", function () {
          postThemeToIframe(iframe, getEffectiveTheme());
        });
      })(themeIframes[i]);
    }

    window.addEventListener("message", function (e) {
      if (!e.data || !e.data.type) return;
      for (var j = 0; j < themeIframes.length; j++) {
        var readyType = themeIframes[j].getAttribute("data-theme-iframe");
        if (readyType && e.data.type === readyType) {
          postThemeToIframe(themeIframes[j], getEffectiveTheme());
        }
      }
    });
  }

  var colorSchemeQuery = window.matchMedia && window.matchMedia("(prefers-color-scheme: light)");
  if (colorSchemeQuery && colorSchemeQuery.addEventListener) {
    colorSchemeQuery.addEventListener("change", function (e) {
      if (!getStoredTheme()) {
        applyTheme(e.matches ? "light" : "dark");
      }
    });
  }

  document.addEventListener("click", function (e) {
    if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) {
      return;
    }
    var anchor = e.target && e.target.closest ? e.target.closest("a.heading-anchor") : null;
    if (!anchor) return;
    var href = anchor.getAttribute("href");
    if (!href || href.charAt(0) !== "#") return;
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(anchor.href).then(function () {
        anchor.classList.add("is-copied");
        clearTimeout(anchor._copyTimer);
        anchor._copyTimer = setTimeout(function () {
          anchor.classList.remove("is-copied");
        }, 1400);
      }).catch(function () {});
    }
  });
})();
