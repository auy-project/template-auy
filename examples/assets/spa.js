// Cliente de exemplo: intercepta só formulários para /partial/ e troca o alvo.
// O servidor continua dono do HTML; o navegador não interpreta template.
const STATUS = "status";

function announce(message) {
  const live = document.getElementById(STATUS);
  if (live) {
    live.textContent = message;
  }
}

document.addEventListener("submit", (event) => {
  const form = event.target;
  if (!(form instanceof HTMLFormElement)) {
    return;
  }
  const path = new URL(form.action).pathname;
  if (!path.startsWith("/partial/")) {
    return;
  }
  event.preventDefault();
  const target = document.getElementById(path.split("/").pop());
  if (!target) {
    return;
  }
  target.setAttribute("aria-busy", "true");
  fetch(form.action, {
    method: form.method.toUpperCase(),
    body: new FormData(form),
    credentials: "same-origin",
    headers: { Accept: "text/html" },
  })
    .then((response) => (response.ok ? response.text() : Promise.reject(response.status)))
    .then((text) => {
      target.innerHTML = text;
      announce("Atualizado.");
    })
    .catch(() => announce("Não foi possível atualizar."))
    .finally(() => target.removeAttribute("aria-busy"));
});
