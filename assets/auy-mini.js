// Cliente mínimo: submit declarado, swap fechado, foco e anúncio. Sem expressão avaliada.
const ACTION = "data-auy-action";
const TARGET = "data-auy-target";
const SWAP = "data-auy-swap";
const FOCUS = "data-auy-focus";
const LIVE = "data-auy-live";

function region(id) {
  return document.getElementById(id);
}

function parsed(text) {
  const doc = new DOMParser().parseFromString(`<template>${text}</template>`, "text/html");
  const template = doc.querySelector("template");
  return template ? template.content : document.createDocumentFragment();
}

function apply(target, swap, body) {
  const fragment = parsed(body);
  switch (swap) {
    case "inner":
      target.replaceChildren(fragment);
      break;
    case "outer":
      target.replaceWith(fragment);
      break;
    case "before-begin":
      target.before(fragment);
      break;
    case "after-begin":
      target.prepend(fragment);
      break;
    case "before-end":
      target.append(fragment);
      break;
    case "after-end":
      target.after(fragment);
      break;
    case "delete":
      target.remove();
      break;
    default:
      break;
  }
}

function announce(id, message) {
  const live = region(id);
  if (live) {
    live.textContent = message;
  }
}

async function submit(form) {
  const action = form.getAttribute(ACTION);
  const targetId = form.getAttribute(TARGET);
  const swap = form.getAttribute(SWAP);
  if (!action || !targetId || !swap) {
    return;
  }
  const target = region(targetId);
  if (!target) {
    return;
  }
  target.setAttribute("aria-busy", "true");
  try {
    const response = await fetch(action, {
      method: form.method.toUpperCase(),
      body: new FormData(form),
      credentials: "same-origin",
      headers: { Accept: "text/html" },
    });
    if (!response.ok) {
      announce(form.getAttribute(LIVE), "Não foi possível atualizar.");
      return;
    }
    apply(target, swap, await response.text());
    const focus = form.getAttribute(FOCUS);
    if (focus) {
      region(focus)?.focus();
    }
    announce(form.getAttribute(LIVE), "Atualizado.");
  } finally {
    target.removeAttribute("aria-busy");
  }
}

document.addEventListener("submit", (event) => {
  const form = event.target;
  if (form instanceof HTMLFormElement && form.hasAttribute(ACTION)) {
    event.preventDefault();
    void submit(form);
  }
});
