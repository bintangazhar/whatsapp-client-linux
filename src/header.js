// Runs in a private Chromium world. Never expose native actions to page scripts.
({names,current,icon}) => {
  if (location.origin !== 'https://web.whatsapp.com' || window !== top) return;
  function mount() {
    if (!document.body || document.getElementById('wa-linux-header')) return;
    const host = document.createElement('div');
    host.id = 'wa-linux-header';
    const root = host.attachShadow({mode:'closed'});
    const add = (parent, tag, text='') => {
      const el = document.createElement(tag);
      el.textContent = text;
      parent.append(el);
      return el;
    };
    add(root,'style',`
      :host {all:initial;position:fixed;inset:0 0 auto;z-index:2147483646;color-scheme:light dark;
        font:14px system-ui,sans-serif;color:light-dark(#242424,#fafafa);direction:ltr}
      nav {height:46px;display:flex;align-items:center;justify-content:space-between;
        padding:0 7px;background:light-dark(#ebebeb,#303030);box-shadow:0 1px 3px #0003}
      button {display:flex;align-items:center;gap:8px;background:none;color:inherit;
        font:inherit;border:0;border-radius:8px;padding:8px 10px;cursor:pointer}
      button:hover,button[aria-expanded=true] {background:light-dark(#0001,#fff2)}
      nav>button:first-child {font-weight:650;max-width:85%}
      span {overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
      nav>button:nth-child(2) {font-size:19px;line-height:18px}
      section {position:absolute;top:43px;min-width:230px;max-width:85vw;max-height:70vh;
        overflow:auto;background:light-dark(white,#383838);padding:6px;border-radius:12px;
        box-shadow:0 4px 18px #0003;border:1px solid #8884}
      section button {width:100%;justify-content:space-between}
      hr {border:0;border-top:1px solid #8884}
      small {color:#25b765;font-weight:700}
    `);
    const bar = add(root,'nav');
    const picker = add(bar,'button');
    const logo = add(picker,'img');
    logo.width=logo.height=22;
    logo.src='data:image/svg+xml,'+encodeURIComponent(icon);
    add(picker,'span', current==='default'?'WhatsApp':current);
    const badge=add(picker,'small');
    const update=()=>{ badge.textContent=document.title.match(/^\(\d+\)/)?.[0] || ''; };
    update();
    new MutationObserver(update).observe(document.head,{childList:true,subtree:true,characterData:true});
    add(picker,'b','⌄');
    const menu=add(bar,'button','☰');
    const close=()=>root.querySelectorAll('section').forEach(p=>p.hidden=true);
    function popup(btn,label,edge) {
      btn.title=label;
      btn.setAttribute('aria-label',label);
      const panel=add(root,'section');
      panel.style[edge]='6px';
      panel.hidden=true;
      btn.onclick=e=>{
        if (!e.isTrusted) return;
        const show=panel.hidden;
        close();
        panel.hidden=!show;
      };
      return panel;
    }
    const accounts=popup(picker,'Switch account','left');
    const actions=popup(menu,'Menu','right');
    const item=(panel,label,action)=>{
      const b=add(panel,'button');
      add(b,'span',label);
      b.onclick=e=>{ if(e.isTrusted){close(); action();} };
      return b;
    };
    const native=window.waLinuxAction;
    const list=()=>{
      accounts.replaceChildren();
      names.forEach(name=>{
        const row=item(accounts,name,()=>{if(name!==current)native('open:'+name)});
        if(name===current)add(row,'b','✓');
      });
      add(accounts,'hr');
      item(accounts,'Add account…',()=>native('manage'));
    };
    list();
    native("ready");
    window.waLinuxAccounts=next=>{names=next;list()};
    picker.addEventListener('click',e=>{if(e.isTrusted)native('refresh')});
    item(actions,'Back',()=>history.back());
    item(actions,'Forward',()=>history.forward());
    item(actions,'Reload',()=>location.reload());
    item(actions,'Full screen',()=>document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen());
    add(actions,'hr');
    item(actions,'Manage accounts…',()=>native('manage'));
    item(actions,'Close window',()=>window.close());
    document.addEventListener('pointerdown',e=>{if(e.target!==host)close()},true);
    document.addEventListener('keydown',e=>{if(e.key==='Escape')close()},true);
    add(document.head,'style',`
      body:has(> #wa-linux-header) {box-sizing:border-box!important;padding-top:46px!important}
      body:has(> #wa-linux-header) > #app {height:calc(100dvh - 46px)!important;max-height:calc(100dvh - 46px)!important}
    `);
    document.body.append(host);
  }
  if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',mount,{once:true});
  else mount();
}
