/** The page of the plugin. The address says which router is shown, or which widget of it. */

import { drawFace, isThere, trouble } from "./faces.js";
import { ask, el, icon, say, speak } from "./kit.js";
import { adding, heading, option } from "./setup.js";
import { speedText } from "./words.js";

const AWAY_AFTER = 3000;
const REDRAW_EVERY = 60_000;
const main = document.querySelector("main");
const asked = Object.fromEntries(new URLSearchParams(location.search));
document.documentElement.dataset.widget = asked.widget ?? "";

let home;
let open = asked.router;
let welcome;

function go(to) {
  open = to;
  draw();
  scrollTo(0, 0);
}

/** A window over the page. What is behind it waits until it is closed. */
function over(make) {
  const dialog = el("dialog", { onclose: () => dialog.remove() });
  dialog.append(make(() => dialog.close()));
  document.body.append(dialog);
  dialog.showModal();
}

const addRouter = () =>
  over((close) =>
    adding((id) => {
      close();
      refresh().then(() => go(id));
    }, close),
  );

const addButton = () => el("button", { type: "button", className: "add", data: { key: "add" }, onclick: addRouter }, icon("plus"), say("Add a router"));

const header = (router) =>
  el(
    "header",
    { className: "bar" },
    home.routers.length > 1 ? el("button", { type: "button", className: "round", data: { key: "back" }, ariaLabel: say("All routers"), onclick: () => go(undefined) }, icon("back")) : el("i"),
    el("h1", {}, router.name),
    el("i"),
  );

const tile = (router, name, size) => isThere(router, name) && el("div", { className: `tile ${size}` }, drawFace(router, name));

function rename(router) {
  over((close) => {
    const field = el("input", { value: router.name, maxLength: 60, ariaLabel: say("Name"), required: true });
    const problem = el("small", { className: "signal", role: "alert" });
    const send = async (event) => {
      event.preventDefault();
      try {
        await ask("PATCH", `routers/${router.id}`, { name: field.value });
        close();
      } catch ({ message }) {
        problem.textContent = say(message);
      }
    };
    return el("form", { className: "panel", onsubmit: send }, el("h2", {}, say("Name")), field, problem, el("div", { className: "choices" }, el("button", { type: "button", className: "plain", onclick: close }, say("Cancel")), el("button", { className: "main" }, say("Save"))));
  });
}

function remove(router) {
  over((close) => {
    const forget = async () => {
      close();
      await ask("DELETE", `routers/${router.id}`).catch(complain);
      go(undefined);
    };
    return el(
      "div",
      { className: "panel" },
      el("h2", {}, say("Remove {name}?", { name: router.name })),
      el("small", {}, say("Its widgets go too. Nothing changes in the router.")),
      el("div", { className: "choices" }, el("button", { type: "button", className: "plain", onclick: close }, say("Cancel")), el("button", { type: "button", className: "main danger", onclick: forget }, say("Remove"))),
    );
  });
}

/** Which interface leads to the internet. The plugin only guesses it. */
function chooseInternet(router) {
  over((close) => {
    const choose = async (path) => {
      close();
      await ask("PUT", `routers/${router.id}/internet`, { path }).catch(complain);
    };
    const current = router.ports.find(({ isInternet }) => isInternet)?.path;
    return el(
      "div",
      { className: "panel" },
      heading(say("Where is the internet?"), close),
      el("div", { className: "options" }, router.interfaces.map(({ name, path }) => option(name, undefined, { isChosen: path === current, onclick: () => choose(path) }))),
    );
  });
}

function settings(router) {
  const internet = router.ports.find(({ isInternet }) => isInternet);
  return el(
    "section",
    {},
    el("h2", {}, say("Settings")),
    el(
      "div",
      { className: "tile settings" },
      el("div", { className: "source" }, el("i", { className: "disc" }, icon("router")), el("span", { className: "left" }, el("strong", {}, say("Address")), el("small", {}, router.address)), el("i")),
      internet &&
        el(
          "div",
          { className: "source" },
          el("i", { className: "disc" }, icon("internet")),
          el("span", { className: "left" }, el("strong", {}, say("Internet")), el("small", {}, say("The way out of the home"))),
          el("button", { type: "button", className: "chip", data: { key: "internet" }, onclick: () => chooseInternet(router) }, internet.name, icon("swap", 14)),
        ),
      el(
        "div",
        { className: "choices" },
        el("button", { type: "button", className: "plain", data: { key: "rename" }, onclick: () => rename(router) }, say("Rename")),
        el("button", { type: "button", className: "plain", data: { key: "remove" }, onclick: () => remove(router) }, say("Remove")),
      ),
    ),
    addButton(),
  );
}

const routerPage = (router) => [
  header(router),
  router.trouble && el("small", { className: "signal told", role: "status" }, trouble(router)),
  el("section", { className: "tiles" }, tile(router, "all", "large-tile"), el("div", { className: "column" }, tile(router, "resources", "wide"), tile(router, "ports", "wide"))),
  el("section", { className: "tiles" }, tile(router, "internet", "small"), tile(router, "data", "small")),
  home.mayManage && settings(router),
];

const overview = () => [
  el(
    "section",
    { className: "tiles" },
    home.routers.map((router) =>
      el(
        "button",
        { type: "button", className: "tile small open", data: { key: router.id }, onclick: () => go(router.id) },
        el("i", { className: "disc" }, icon("router")),
        el("strong", {}, router.name),
        router.trouble || !router.internet ? el("small", { className: "signal" }, trouble(router)) : el("small", {}, speedText(router.internet.down)),
      ),
    ),
  ),
  home.mayManage && addButton(),
];

function content() {
  const router = home.routers.find(({ id }) => id === open) ?? (home.routers.length === 1 && !asked.widget ? home.routers[0] : undefined);
  if (asked.widget) {
    return [router ? drawFace(router, asked.widget) : el("p", { className: "face" }, say("This router is gone"))];
  }
  if (router) {
    return routerPage(router);
  }
  if (home.routers.length > 0) {
    return overview();
  }
  return [home.mayManage ? (welcome ??= el("section", { className: "welcome" }, adding(() => refresh()))) : el("p", { className: "welcome" }, say("No routers yet"))];
}

/** Draws all of it again and gives the focus back. */
function draw() {
  if (!home) {
    return;
  }
  const shown = content().filter(Boolean);
  if (shown[0] === welcome && main.contains(welcome)) {
    return;
  }
  const focused = document.activeElement?.closest("main [data-key]")?.dataset.key;
  main.replaceChildren(...shown);
  main.ariaBusy = "false";
  if (focused) {
    main.querySelector(`[data-key="${CSS.escape(focused)}"]`)?.focus({ preventScroll: true });
  }
}

async function refresh() {
  try {
    home = await ask("GET", "home");
    if (home.routers.length > 0) {
      welcome = undefined;
    }
    draw();
  } catch (problem) {
    complain(problem);
  }
}

let notice;

function complain(problem) {
  console.error(problem);
  notice?.remove();
  notice = el("p", { className: "notice", role: "alert" }, say(problem.message));
  document.body.append(notice);
  setTimeout((shown) => shown.remove(), 6000, notice);
}

main.ariaBusy = "true";
await speak(document.documentElement.lang);
window.addEventListener("open-home", async ({ detail }) => {
  await speak(detail.language);
  welcome = undefined;
  draw();
});
setInterval(draw, REDRAW_EVERY);

let away;
const changes = new EventSource("api/changes");
changes.onmessage = refresh;
changes.onopen = () => {
  clearTimeout(away);
  away = undefined;
  document.documentElement.dataset.away = "false";
  refresh();
};
changes.onerror = () => {
  away ??= setTimeout(() => {
    document.documentElement.dataset.away = "true";
  }, AWAY_AFTER);
};
