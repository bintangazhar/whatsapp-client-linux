// WhatsApp remounts its drag overlay during dragover. Consume this native
// file drag before the overlay can replace Chromium's current target.
(() => {
    const composer = document.querySelector('footer [contenteditable="true"]');
    if (!composer?.getClientRects().length) return;
    window.__waNativeDrop?.abort();
    const controller = new AbortController();
    window.__waNativeDrop = controller;
    controller.signal.addEventListener('abort', () => delete window.__waNativeDrop);
    const handle = event => {
        if (!event.isTrusted || !event.dataTransfer?.types.includes('Files')) return;
        event.preventDefault();
        event.stopImmediatePropagation();
        if (event.type === 'dragover') event.dataTransfer.dropEffect = 'copy';
        if (event.type !== 'drop') return;
        controller.abort();
        if (composer !== document.querySelector('footer [contenteditable="true"]') ||
            !composer.getClientRects().length) return;
        const data = new DataTransfer();
        for (const file of event.dataTransfer.files) data.items.add(file);
        if (!data.files.length) return;
        composer.focus();
        composer.dispatchEvent(new ClipboardEvent('paste', {
            clipboardData: data, bubbles: true, cancelable: true, composed: true
        }));
    };
    for (const name of ['dragenter', 'dragover', 'dragleave', 'drop'])
        window.addEventListener(name, handle, {capture: true, signal: controller.signal});
    setTimeout(() => controller.abort(), 3500);
})();
