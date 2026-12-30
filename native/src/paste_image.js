(() => {
    const active = document.activeElement;
    const target = active?.isContentEditable ? active
        : document.querySelector('footer [contenteditable="true"]');
    if (!target || !target.getClientRects().length) return;
    target.focus();
    const bytes = Uint8Array.fromBase64('__PNG__');
    const data = new DataTransfer();
    data.items.add(new File([bytes], 'clipboard.png', {type: 'image/png'}));
    target.dispatchEvent(new ClipboardEvent('paste', {
        clipboardData: data, bubbles: true, cancelable: true, composed: true
    }));
})();
