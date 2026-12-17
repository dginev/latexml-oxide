'use strict';
// A same-document destination outside the dialog must no longer be inert
// when the browser performs its ordinary fragment navigation.
function followArticleFragment(event) {
  if (event.defaultPrevented || event.button !== 0 || event.altKey ||
      event.ctrlKey || event.metaKey || event.shiftKey) return;
  const link=event.target.closest('a[href^="#"]:not([download])');
  if (!link || (link.target && link.target.toLowerCase() !== '_self')) return;
  const fragment=link.hash.slice(1);
  let id=fragment;
  try { id=decodeURIComponent(fragment); } catch {}
  const destination=document.getElementById(id);
  if (destination && !event.currentTarget.contains(destination)) event.currentTarget.close();
}
if ('commandForElement' in HTMLButtonElement.prototype) {
  const endnotes=document.querySelector('section[role="doc-endnotes"]');
  if (endnotes) {
    const dialogs=[];
    for (const source of document.querySelectorAll('a[role="doc-noteref"]')) {
      const content=document.getElementById(source.getAttribute('href').slice(1));
      const label=source.getAttribute('aria-label');
      if (!content?.closest('li') || !label) continue;
      const dialog=document.createElement('dialog');
      dialog.id=content.id+'-dialog';
      dialog.className='ltx_endnote_dialog';
      dialog.addEventListener('click',followArticleFragment);
      dialog.setAttribute('aria-label',label);
      const invoker=document.createElement('button');
      invoker.id=source.id;
      invoker.type='button';
      invoker.className=source.className;
      invoker.setAttribute('aria-label',label);
      invoker.setAttribute('commandfor',dialog.id);
      invoker.setAttribute('command','show-modal');
      invoker.textContent=source.textContent;
      const form=document.createElement('form');
      form.method='dialog';
      const back=document.createElement('button');
      back.textContent='Return to text';
      form.append(back);
      const item=content.closest('li');
      content.querySelector(':scope > .ltx_endnote_mark')?.remove();
      content.setAttribute('autofocus','');
      dialog.append(content,form);
      dialogs.push(dialog);
      item.remove();
      source.replaceWith(invoker);
    }
    endnotes.after(...dialogs);
    if (!endnotes.querySelector('li')) endnotes.remove();
    // A modal is in the browser's top layer and prints out of document order.
    // Print it in flow, then restore the reader's place when printing ends.
    let printState;
    window.addEventListener('beforeprint', () => {
      if (printState) return;
      const dialog=dialogs.find(note => note.open);
      if (!dialog) return;
      printState={dialog, focused: document.activeElement, scrollTop: dialog.scrollTop};
      dialog.close();
    });
    window.addEventListener('afterprint', () => {
      if (!printState) return;
      const {dialog, focused, scrollTop}=printState;
      printState=undefined;
      if (!dialog.isConnected || dialog.open) return;
      dialog.showModal();
      if (dialog.contains(focused)) focused.focus({preventScroll: true});
      dialog.scrollTop=scrollTop;
    });
  }
}
