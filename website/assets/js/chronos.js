(function () {
  "use strict";

  var root = document.documentElement;

  function $(selector, scope) { return (scope || document).querySelector(selector); }
  function $all(selector, scope) { return Array.prototype.slice.call((scope || document).querySelectorAll(selector)); }

  // Theme ------------------------------------------------------------------

  function setupTheme() {
    var button = $(".theme-toggle");
    if (!button) return;
    function label() {
      var dark = root.dataset.theme === "dark";
      button.setAttribute("aria-label", dark ? "Switch to light theme" : "Switch to dark theme");
    }
    label();
    button.addEventListener("click", function () {
      root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
      try { localStorage.setItem("chronos-theme", root.dataset.theme); } catch (e) { /* private mode */ }
      label();
    });
  }

  // Mobile navigation ------------------------------------------------------

  function setupNav() {
    var toggle = $(".nav-toggle");
    var scrim = $(".nav-scrim");
    if (!toggle || !scrim) return;
    function set(open) {
      document.body.classList.toggle("nav-open", open);
      toggle.setAttribute("aria-expanded", String(open));
      toggle.setAttribute("aria-label", open ? "Close navigation" : "Open navigation");
      scrim.hidden = !open;
    }
    toggle.addEventListener("click", function () { set(!document.body.classList.contains("nav-open")); });
    scrim.addEventListener("click", function () { set(false); });
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && document.body.classList.contains("nav-open")) { set(false); toggle.focus(); }
    });
  }

  // Headings, tables, code -------------------------------------------------

  function enhanceContent(content) {
    $all("h2[id], h3[id], h4[id]", content).forEach(function (h) {
      var a = document.createElement("a");
      a.className = "heading-anchor";
      a.href = "#" + h.id;
      a.setAttribute("aria-label", "Link to this section");
      a.textContent = "#";
      h.append(a);
    });

    $all("table", content).forEach(function (table) {
      if (table.parentElement.classList.contains("table-wrap")) return;
      var wrap = document.createElement("div");
      wrap.className = "table-wrap";
      table.before(wrap);
      wrap.append(table);
    });

    if (!navigator.clipboard) return;
    $all("div.highlighter-rouge", content).forEach(function (block) {
      var code = $("pre", block);
      if (!code) return;
      var button = document.createElement("button");
      button.type = "button";
      button.className = "copy-button";
      button.textContent = "Copy";
      button.addEventListener("click", function () {
        navigator.clipboard.writeText(code.innerText.replace(/\n$/, "")).then(function () {
          button.textContent = "Copied";
          button.setAttribute("data-copied", "");
          setTimeout(function () { button.textContent = "Copy"; button.removeAttribute("data-copied"); }, 1600);
        });
      });
      block.append(button);
    });
  }

  // On this page -----------------------------------------------------------

  function headingText(h) {
    var clone = h.cloneNode(true);
    $all(".heading-anchor", clone).forEach(function (a) { a.remove(); });
    return clone.textContent.trim();
  }

  function setupToc(content) {
    var toc = $(".toc");
    if (!toc) return;
    var headings = $all("h2[id], h3[id]", content);
    if (headings.length < 2) return;

    var list = $(".toc-list", toc);
    var links = headings.map(function (h) {
      var li = document.createElement("li");
      li.className = "toc-" + h.tagName.toLowerCase();
      var a = document.createElement("a");
      a.href = "#" + h.id;
      a.textContent = headingText(h);
      li.append(a);
      list.append(li);
      return a;
    });
    toc.hidden = false;

    if (!("IntersectionObserver" in window)) return;
    var visible = new Set();
    var observer = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) { if (e.isIntersecting) visible.add(e.target); else visible.delete(e.target); });
      var current = headings.find(function (h) { return visible.has(h); });
      if (!current) {
        var top = window.scrollY;
        current = headings.filter(function (h) { return h.offsetTop < top + 120; }).pop() || headings[0];
      }
      links.forEach(function (a, i) {
        var on = headings[i] === current;
        a.classList.toggle("active", on);
        if (on) a.setAttribute("aria-current", "location"); else a.removeAttribute("aria-current");
      });
    }, { rootMargin: "-64px 0px -65% 0px" });
    headings.forEach(function (h) { observer.observe(h); });
  }

  // Search -----------------------------------------------------------------
  // Fetches every page in the sidebar on first use and searches its sections.

  function setupSearch() {
    var input = $("#search-input");
    var panel = $("#search-results");
    if (!input || !panel) return;

    var pages = $all(".sidebar a:not([data-external])").map(function (a) { return { url: a.href, title: a.textContent.trim() }; });
    var index = null;
    var loading = null;
    var selected = -1;

    function load() {
      if (loading) return loading;
      loading = Promise.all(pages.map(function (page) {
        return fetch(page.url).then(function (r) { return r.ok ? r.text() : ""; }).then(function (html) {
          var doc = new DOMParser().parseFromString(html, "text/html");
          var content = doc.querySelector(".content");
          if (!content) return [];
          var sections = [];
          var current = { page: page.title, title: page.title, url: page.url, text: "" };
          Array.prototype.forEach.call(content.children, function (el) {
            if (el.matches(".page-footer")) return;
            if (/^H[1-4]$/.test(el.tagName) && el.id) {
              if (current.text || current.title !== page.title) sections.push(current);
              current = { page: page.title, title: el.textContent.trim(), url: page.url.split("#")[0] + "#" + el.id, text: "" };
            } else if (!/^H1$/.test(el.tagName)) {
              current.text += " " + el.textContent.replace(/\s+/g, " ");
            }
          });
          sections.push(current);
          return sections;
        }).catch(function () { return []; });
      })).then(function (lists) { index = [].concat.apply([], lists); });
      return loading;
    }

    function escapeHtml(s) {
      return s.replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; });
    }

    function highlight(text, terms) {
      var html = escapeHtml(text);
      terms.forEach(function (t) {
        var safe = escapeHtml(t).replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        html = html.replace(new RegExp("(" + safe + ")", "gi"), "<mark>$1</mark>");
      });
      return html;
    }

    function snippet(text, term) {
      var at = text.toLowerCase().indexOf(term);
      if (at < 0) return text.trim().slice(0, 110);
      var start = Math.max(0, at - 40);
      return (start > 0 ? "…" : "") + text.slice(start, start + 120).trim() + "…";
    }

    function search(query) {
      var terms = query.toLowerCase().split(/\s+/).filter(Boolean);
      if (!terms.length || !index) return [];
      return index.map(function (s) {
        var title = s.title.toLowerCase();
        var body = s.text.toLowerCase();
        var score = 0;
        for (var i = 0; i < terms.length; i++) {
          var inTitle = title.indexOf(terms[i]) >= 0;
          var inBody = body.indexOf(terms[i]) >= 0;
          if (!inTitle && !inBody) return null;
          score += inTitle ? 10 : 1;
        }
        return { s: s, score: score };
      }).filter(Boolean).sort(function (a, b) { return b.score - a.score; }).slice(0, 12).map(function (r) { return r.s; });
    }

    function open(isOpen) {
      panel.hidden = !isOpen;
      input.setAttribute("aria-expanded", String(isOpen));
    }

    function select(i) {
      var items = $all("a", panel);
      if (!items.length) return;
      selected = (i + items.length) % items.length;
      items.forEach(function (a, n) { a.setAttribute("aria-selected", String(n === selected)); });
      items[selected].scrollIntoView({ block: "nearest" });
      input.setAttribute("aria-activedescendant", items[selected].id);
    }

    function render() {
      var query = input.value.trim();
      selected = -1;
      input.removeAttribute("aria-activedescendant");
      if (!query) { open(false); return; }
      if (!index) { panel.innerHTML = '<p class="search-empty">Loading…</p>'; open(true); return; }
      var terms = query.toLowerCase().split(/\s+/).filter(Boolean);
      var results = search(query);
      if (!results.length) {
        panel.innerHTML = '<p class="search-empty">No matches for “' + escapeHtml(query) + '”. Try a word like “charging” or “offline”.</p>';
      } else {
        panel.innerHTML = results.map(function (s, i) {
          return '<a id="search-result-' + i + '" role="option" aria-selected="false" href="' + escapeHtml(s.url) + '">' +
            (s.title !== s.page ? '<span class="result-page">' + escapeHtml(s.page) + "</span>" : "") +
            '<span class="result-title">' + highlight(s.title, terms) + "</span>" +
            (s.text.trim() ? '<span class="result-snippet">' + highlight(snippet(s.text, terms[0]), terms) + "</span>" : "") +
            "</a>";
        }).join("");
      }
      open(true);
    }

    input.addEventListener("focus", function () { load().then(render); });
    input.addEventListener("input", function () { load().then(render); render(); });
    input.addEventListener("keydown", function (e) {
      if (e.key === "ArrowDown") { e.preventDefault(); select(selected + 1); }
      else if (e.key === "ArrowUp") { e.preventDefault(); select(selected - 1); }
      else if (e.key === "Enter") {
        var items = $all("a", panel);
        var target = items[selected >= 0 ? selected : 0];
        if (target) { e.preventDefault(); window.location.href = target.href; open(false); }
      } else if (e.key === "Escape") { input.value = ""; open(false); input.blur(); }
    });
    panel.addEventListener("click", function () { open(false); });
    document.addEventListener("click", function (e) { if (!e.target.closest(".search")) open(false); });
    document.addEventListener("keydown", function (e) {
      var typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement.tagName) || document.activeElement.isContentEditable;
      if ((e.key === "/" && !typing) || (e.key.toLowerCase() === "k" && (e.ctrlKey || e.metaKey))) {
        e.preventDefault();
        input.focus();
        input.select();
      }
    });
  }

  // Tray demo on the home page ---------------------------------------------
  // Texts follow TRAY-004 and TRAY-005 in docs/spec/app/tray-app.md.

  var TRAY_STATES = {
    online: ["Chronos", "Keyboard: 52%", "Mouse: 26%"],
    charging: ["Chronos", "Keyboard: 61% (charging)", "Mouse: 26%"],
    asleep: ["Chronos", "Keyboard: 52%", "Mouse: 26% (offline, 14:05)"],
    none: ["Chronos", "Devices: not found"]
  };

  function setupTrayDemo() {
    var tooltip = $(".tray-tooltip");
    if (!tooltip) return;
    $all('input[name="tray-state"]').forEach(function (radio) {
      radio.addEventListener("change", function () {
        tooltip.textContent = "";
        TRAY_STATES[radio.value].forEach(function (text) {
          var line = document.createElement("span");
          line.textContent = text;
          tooltip.append(line);
        });
      });
    });
  }

  document.addEventListener("DOMContentLoaded", function () {
    setupTheme();
    setupNav();
    var content = $(".content");
    if (content) {
      enhanceContent(content);
      setupToc(content);
    }
    setupSearch();
    setupTrayDemo();
  });
})();
