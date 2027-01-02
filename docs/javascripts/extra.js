const resetSidebar = () => {
  const nav = document.querySelector('.wy-side-scroll');
  if (nav) nav.scrollTop = 0;
};

// Evita que o tema role a sidebar até o item ativo no carregamento.
const nativeScrollIntoView = Element.prototype.scrollIntoView;
Element.prototype.scrollIntoView = function (...args) {
  if (this.closest && this.closest('.wy-menu-vertical')) return;
  return nativeScrollIntoView.apply(this, args);
};

const THEME_KEY = 'docs-theme';
const root = document.documentElement;

try {
  const saved = localStorage.getItem(THEME_KEY);
  if (saved === 'dark' || saved === 'light') root.dataset.theme = saved;
} catch (_) {}

const currentTheme = () => (root.dataset.theme === 'dark' ? 'dark' : 'light');

const updateThemeButtons = () => {
  const dark = currentTheme() === 'dark';
  const label = dark ? 'Ativar tema claro' : 'Ativar tema escuro';
  document.querySelectorAll('.theme-toggle').forEach((button) => {
    button.textContent = dark ? '☀ Claro' : '☾ Escuro';
    button.setAttribute('aria-label', label);
    button.title = label;
  });
};

const applyTheme = (theme) => {
  root.dataset.theme = theme;
  try {
    localStorage.setItem(THEME_KEY, theme);
  } catch (_) {}
  updateThemeButtons();
};

const createThemeButton = (id) => {
  const button = document.createElement('button');
  if (id) button.id = id;
  button.type = 'button';
  button.className = 'theme-toggle';
  button.addEventListener('click', () => {
    applyTheme(currentTheme() === 'dark' ? 'light' : 'dark');
  });
  return button;
};

const initThemeToggle = () => {
  const aside = document.querySelector('.wy-breadcrumbs-aside');
  if (aside && !aside.querySelector('.theme-toggle')) {
    aside.prepend(createThemeButton('theme-toggle'));
  }
  const top = document.querySelector('.wy-nav-top');
  if (top && !top.querySelector('.theme-toggle')) {
    top.append(createThemeButton());
  }
  updateThemeButtons();
};

const copyText = async (text) => {
  if (navigator.clipboard && window.isSecureContext) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const area = document.createElement('textarea');
  area.value = text;
  area.style.position = 'fixed';
  area.style.opacity = '0';
  document.body.append(area);
  area.select();
  document.execCommand('copy');
  area.remove();
};

const initCodeBlocks = () => {
  document.querySelectorAll('.rst-content pre').forEach((pre) => {
    if (pre.parentElement && pre.parentElement.classList.contains('code-block')) return;
    const code = pre.querySelector('code');
    if (!code) return;
    const match = code.className.match(/language-([\w-]+)/);
    const language = match ? match[1] : 'código';

    const block = document.createElement('div');
    block.className = 'code-block';
    const header = document.createElement('div');
    header.className = 'code-header';
    const label = document.createElement('span');
    label.textContent = language;
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'code-copy';
    button.textContent = 'Copiar';
    button.setAttribute('aria-label', `Copiar bloco de código ${language}`);
    button.addEventListener('click', async () => {
      try {
        await copyText(code.innerText);
        button.textContent = 'Copiado';
        setTimeout(() => {
          button.textContent = 'Copiar';
        }, 1500);
      } catch (_) {
        button.textContent = 'Erro';
      }
    });
    header.append(label, button);
    pre.parentNode.insertBefore(block, pre);
    block.append(header, pre);
  });
};

const initToc = () => {
  const content = document.querySelector('.rst-content');
  const container = document.querySelector('.wy-nav-content');
  if (!content || !container) return;
  if (content.querySelector('.doc-hero')) {
    container.classList.add('doc-home');
    return;
  }
  const headings = [...content.querySelectorAll('.document h2[id], .document h3[id]')];
  if (headings.length < 2) return;

  const aside = document.createElement('aside');
  aside.className = 'doc-toc';
  aside.setAttribute('aria-label', 'Nesta página');
  const title = document.createElement('p');
  title.className = 'doc-toc-title';
  title.textContent = 'Nesta página';
  const list = document.createElement('ul');
  const links = new Map();

  headings.forEach((heading) => {
    const clone = heading.cloneNode(true);
    clone.querySelectorAll('.headerlink').forEach((link) => link.remove());
    const item = document.createElement('li');
    if (heading.tagName === 'H3') item.className = 'toc-sub';
    const link = document.createElement('a');
    link.href = `#${heading.id}`;
    link.textContent = clone.textContent.trim();
    item.append(link);
    list.append(item);
    links.set(heading.id, link);
  });

  aside.append(title, list);
  container.append(aside);
  container.classList.add('has-toc');

  const updateActive = () => {
    let current = headings[0];
    for (const heading of headings) {
      if (heading.getBoundingClientRect().top <= 140) current = heading;
    }
    links.forEach((link, id) => {
      link.classList.toggle('active', id === current.id);
    });
  };

  let scheduled = false;
  window.addEventListener('scroll', () => {
    if (scheduled) return;
    scheduled = true;
    requestAnimationFrame(() => {
      scheduled = false;
      updateActive();
    });
  });
  updateActive();
};

const initLightbox = () => {
  const shots = document.querySelectorAll('.shot');
  if (!shots.length) return;

  const dialog = document.createElement('dialog');
  dialog.className = 'shot-dialog';
  dialog.setAttribute('aria-label', 'Captura ampliada');
  dialog.innerHTML = '<button type="button" class="shot-close" aria-label="Fechar">✕</button><figure><img alt=""><figcaption></figcaption></figure>';
  document.body.append(dialog);

  const img = dialog.querySelector('img');
  const caption = dialog.querySelector('figcaption');
  const closeButton = dialog.querySelector('.shot-close');

  const open = (source) => {
    img.src = source.src;
    img.alt = source.alt;
    caption.innerHTML = source.closest('.shot').querySelector('figcaption').innerHTML;
    if (typeof dialog.showModal === 'function') dialog.showModal();
    else dialog.setAttribute('open', '');
  };

  closeButton.addEventListener('click', () => dialog.close());
  dialog.addEventListener('click', (event) => {
    if (event.target === dialog) dialog.close();
  });

  shots.forEach((shot) => {
    const source = shot.querySelector('img');
    if (!source) return;
    source.tabIndex = 0;
    source.setAttribute('role', 'button');
    source.setAttribute('aria-label', `Ampliar captura: ${source.alt}`);
    source.addEventListener('click', () => open(source));
    source.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        open(source);
      }
    });
  });
};

document.addEventListener('DOMContentLoaded', () => {
  resetSidebar();
  setTimeout(resetSidebar, 0);
  initThemeToggle();
  initCodeBlocks();
  initToc();
  initLightbox();
});
window.addEventListener('load', resetSidebar);
