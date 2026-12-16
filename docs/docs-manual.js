(function () {
  "use strict";

  // ── Code-block copy helper (delegates to shared site.js copyText) ───────
  window.copyCodeBlock = function (btn) {
    var wrap = btn.closest(".code-wrap");
    if (!wrap) return;
    var code = wrap.querySelector("pre code");
    if (!code) return;
    if (typeof window.copyText === "function") {
      window.copyText(code.textContent || "", btn);
    }
  };

  // ── Client-side manual search ───────────────────────────────────────────
  var searchInput = document.getElementById("docs-search-input");
  var resultsBox = document.getElementById("docs-search-results");
  var indexUrl = document.body.getAttribute("data-search-index");
  var searchData = null;
  var loadingIndex = false;
  var activeIdx = -1;

  function loadIndex(cb) {
    if (searchData) {
      cb(searchData);
      return;
    }
    if (!indexUrl || loadingIndex) return;
    loadingIndex = true;
    fetch(indexUrl)
      .then(function (r) {
        if (!r.ok) throw new Error("HTTP " + r.status);
        return r.json();
      })
      .then(function (data) {
        searchData = data && Array.isArray(data.pages) ? data.pages : [];
        loadingIndex = false;
        cb(searchData);
      })
      .catch(function () {
        loadingIndex = false;
      });
  }

  function scoreMatch(queryTokens, page, section) {
    var titleLow = page.title.toLowerCase();
    var headLow = section.heading.toLowerCase();
    var textLow = section.text.toLowerCase();
    var score = 0;

    for (var i = 0; i < queryTokens.length; i++) {
      var tok = queryTokens[i];
      var inTitle = titleLow.indexOf(tok) !== -1;
      var inHead = headLow.indexOf(tok) !== -1;
      var inText = textLow.indexOf(tok) !== -1;
      if (!inTitle && !inHead && !inText) return 0;
      if (inTitle) score += 10;
      if (inHead) score += 6;
      if (inText) score += 2;
    }
    return score;
  }

  function makeSnippet(text, token) {
    if (!text) return "";
    var low = text.toLowerCase();
    var pos = low.indexOf(token);
    if (pos === -1) return text.slice(0, 110) + (text.length > 110 ? "…" : "");
    var start = Math.max(0, pos - 36);
    var end = Math.min(text.length, pos + token.length + 72);
    var prefix = start > 0 ? "…" : "";
    var suffix = end < text.length ? "…" : "";
    return prefix + text.slice(start, end) + suffix;
  }

  function escapeHtml(s) {
    return s
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function renderResults(query) {
    if (!resultsBox) return;
    var trimmed = query.trim().toLowerCase();
    if (!trimmed) {
      resultsBox.hidden = true;
      resultsBox.innerHTML = "";
      activeIdx = -1;
      return;
    }
    var tokens = trimmed.split(/\s+/).filter(Boolean);
    if (!tokens.length || !searchData) return;

    var hits = [];
    for (var p = 0; p < searchData.length; p++) {
      var page = searchData[p];
      var bestForPage = null;
      for (var s = 0; s < page.sections.length; s++) {
        var sec = page.sections[s];
        var sc = scoreMatch(tokens, page, sec);
        if (sc > 0 && (!bestForPage || sc > bestForPage.score)) {
          bestForPage = {
            score: sc,
            page: page,
            section: sec,
            href: sec.id ? page.url + "#" + sec.id : page.url,
          };
        }
      }
      if (bestForPage) hits.push(bestForPage);
    }

    hits.sort(function (a, b) {
      return b.score - a.score;
    });
    hits = hits.slice(0, 8);
    activeIdx = -1;

    if (!hits.length) {
      resultsBox.innerHTML = '<div class="docs-search-empty">No matches for "' + escapeHtml(query.trim()) + '"</div>';
      resultsBox.hidden = false;
      return;
    }

    var html = "";
    for (var i = 0; i < hits.length; i++) {
      var h = hits[i];
      var subtitle =
        h.section.heading && h.section.heading !== h.page.title
          ? h.page.group + " · " + h.section.heading
          : h.page.group;
      var snippet = makeSnippet(h.section.text || h.page.lead, tokens[0]);
      html +=
        '<a class="docs-search-hit" role="option" href="' +
        escapeHtml(h.href) +
        '">' +
        '<div class="docs-search-hit-title">' +
        escapeHtml(h.page.title) +
        "</div>" +
        '<div class="docs-search-hit-meta">' +
        escapeHtml(subtitle) +
        "</div>" +
        '<div class="docs-search-hit-snippet">' +
        escapeHtml(snippet) +
        "</div></a>";
    }
    resultsBox.innerHTML = html;
    resultsBox.hidden = false;
  }

  function updateActiveOption(options) {
    for (var i = 0; i < options.length; i++) {
      options[i].classList.toggle("active", i === activeIdx);
    }
    if (activeIdx >= 0 && options[activeIdx]) {
      options[activeIdx].scrollIntoView({ block: "nearest" });
    }
  }

  if (searchInput && resultsBox) {
    searchInput.addEventListener("focus", function () {
      loadIndex(function () {
        if (searchInput.value.trim()) renderResults(searchInput.value);
      });
    });

    searchInput.addEventListener("input", function () {
      loadIndex(function () {
        renderResults(searchInput.value);
      });
    });

    searchInput.addEventListener("keydown", function (e) {
      var options = resultsBox.querySelectorAll(".docs-search-hit");
      if (e.key === "Escape") {
        resultsBox.hidden = true;
        searchInput.blur();
        return;
      }
      if (!options.length) return;
      if (e.key === "ArrowDown") {
        e.preventDefault();
        activeIdx = (activeIdx + 1) % options.length;
        updateActiveOption(options);
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        activeIdx = activeIdx <= 0 ? options.length - 1 : activeIdx - 1;
        updateActiveOption(options);
      } else if (e.key === "Enter" && activeIdx >= 0 && options[activeIdx]) {
        e.preventDefault();
        window.location.href = options[activeIdx].getAttribute("href");
      }
    });

    document.addEventListener("click", function (e) {
      if (!e.target.closest(".docs-search")) {
        resultsBox.hidden = true;
      }
    });

    document.addEventListener("keydown", function (e) {
      var tag = document.activeElement && document.activeElement.tagName;
      var inField = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
      if ((e.key === "/" && !inField && !e.metaKey && !e.ctrlKey) || ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k")) {
        e.preventDefault();
        var sidebar = document.getElementById("docs-sidebar");
        if (sidebar && getComputedStyle(sidebar).display === "none") {
          sidebar.classList.add("open");
        }
        searchInput.focus();
        searchInput.select();
      }
    });
  }

  // ── Scroll spy for right-hand "On this page" TOC ────────────────────────
  var tocLinks = Array.prototype.slice.call(document.querySelectorAll(".docs-toc-link"));
  if (tocLinks.length && "IntersectionObserver" in window) {
    var headings = tocLinks
      .map(function (a) {
        var id = (a.getAttribute("href") || "").replace(/^#/, "");
        return id ? document.getElementById(id) : null;
      })
      .filter(Boolean);

    var observer = new IntersectionObserver(
      function (entries) {
        for (var i = 0; i < entries.length; i++) {
          if (entries[i].isIntersecting) {
            var id = entries[i].target.id;
            tocLinks.forEach(function (a) {
              a.classList.toggle("active", a.getAttribute("href") === "#" + id);
            });
            break;
          }
        }
      },
      { rootMargin: "-72px 0px -70% 0px", threshold: 0 }
    );

    headings.forEach(function (h) {
      observer.observe(h);
    });
  }
})();
