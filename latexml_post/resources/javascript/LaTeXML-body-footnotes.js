'use strict';
(() => {
  if (typeof HTMLDialogElement === 'undefined' ||
      typeof HTMLDialogElement.prototype.showModal !== 'function' ||
      !('inert' in HTMLElement.prototype)) return;

  let active;
  let printState;

  function restoreBody(note) {
    if (active !== note) return;
    active = undefined;
    // Move the original node back, preserving IDs, listeners, and rendered math.
    note.outer.append(note.body);
  }

  function followArticleFragment(event) {
    if (event.defaultPrevented || event.button !== 0 || event.altKey ||
        event.ctrlKey || event.metaKey || event.shiftKey) return false;
    const link = event.target.closest('a[href^="#"]:not([download])');
    if (!link || (link.target && link.target.toLowerCase() !== '_self')) return false;
    let id = link.hash.slice(1);
    try { id = decodeURIComponent(id); } catch {}
    const destination = document.getElementById(id);
    return destination && !event.currentTarget.contains(destination);
  }

  function makeDialog(note) {
    // Keep each note's dialog identity and name stable across openings.
    const dialog = document.createElement('dialog');
    dialog.className = 'ltx_footnote_dialog';
    dialog.setAttribute('aria-label', note.label);
    const start = document.createElement('p');
    start.className = 'ltx_footnote_dialog_start';
    start.textContent = 'Note text';
    start.tabIndex = -1;
    start.autofocus = true;
    const back = document.createElement('button');
    back.type = 'button';
    back.textContent = 'Return to text';
    back.addEventListener('click', () => dialog.close());
    dialog.append(start, back);
    dialog.addEventListener('close', () => {
      // Let native Escape or the button restore focus before moving any note
      // content out of the dialog, including the screen reader's current node.
      if (dialog.open || active !== note) return;
      if (document.activeElement !== note.button) note.button.focus({ preventScroll: true });
      restoreBody(note);
    });
    dialog.addEventListener('click', event => {
      if (!followArticleFragment(event)) return;
      dialog.close();
      restoreBody(note);
    });
    document.body.append(dialog);
    return dialog;
  }

  function openNote(note) {
    if (active) {
      if (active.dialog.open) return;
      restoreBody(active);
    }
    const dialog = note.dialog ??= makeDialog(note);
    // Assistive-technology activation need not focus the button first.
    if (document.activeElement !== note.button) note.button.focus({ preventScroll: true });
    dialog.insertBefore(note.body, dialog.lastElementChild);
    active = note;
    dialog.showModal();
    dialog.scrollTop = 0;
  }

  for (const source of document.querySelectorAll('.ltx_body_footnote > .ltx_note_mark > a.ltx_footnote_ref')) {
    const outer = source.parentElement.nextElementSibling;
    const body = outer?.firstElementChild;
    const label = source.getAttribute('aria-label');
    if (!body?.classList.contains('ltx_note_content') || '#'+outer.id !== source.hash || !label) continue;

    const button = document.createElement('button');
    button.id = source.id;
    button.className = source.className;
    button.type = 'button';
    button.setAttribute('aria-label', label);
    button.setAttribute('aria-haspopup', 'dialog');
    button.textContent = source.textContent;
    outer.inert = true;
    outer.setAttribute('aria-hidden', 'true');
    source.replaceWith(button);
    const note = { body, outer, button, label };
    button.addEventListener('click', () => openNote(note));
  }

  window.addEventListener('beforeprint', () => {
    if (!active || !active.dialog.open || printState) return;
    const note = active;
    printState = { note, focus: document.activeElement, top: note.dialog.scrollTop };
    note.dialog.close();
    restoreBody(note);
  });
  window.addEventListener('afterprint', () => {
    if (!printState) return;
    const { note, focus, top } = printState;
    printState = undefined;
    openNote(note);
    if (note.dialog.contains(focus) && document.activeElement !== focus) focus.focus({ preventScroll: true });
    note.dialog.scrollTop = top;
  });
})();
