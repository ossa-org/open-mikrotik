/** Finds and adds a router, and says what to do when it keeps its graphs to itself. */

import { ask, el, icon, say } from "./kit.js";

const button = (properties, ...children) => el("button", { type: "button", ...properties }, ...children);

const waiting = (text) => [el("i", { className: "waiting", role: "status", ariaLabel: text }), el("small", {}, text)];

export const heading = (title, back) =>
  el(
    "header",
    { className: "bar" },
    back ? button({ className: "round", ariaLabel: say("Back"), onclick: back }, icon("back")) : el("i"),
    el("h2", {}, title),
    el("i"),
  );

export const option = (title, under, { isChosen, leads, onclick }) =>
  button(
    { className: "option", ariaPressed: leads ? undefined : String(Boolean(isChosen)), onclick },
    el("span", {}, el("strong", {}, title), under && el("small", {}, under)),
    isChosen ? icon("check", 18) : leads ? icon("more", 18) : null,
  );

/** From nothing to a router on the page. Calls `done` with the id of the new one. */
export function adding(done, cancel) {
  const panel = el("div", { className: "panel" });
  const show = (...children) =>
    panel.replaceChildren(
      ...(cancel ? [heading(say("Add a router"), cancel)] : [el("i", { className: "disc big" }, icon("router", 32)), el("h1", {}, say("Which router?"))]),
      ...children.filter(Boolean),
    );

  async function look() {
    show(...waiting(say("Looking around the network")));
    choose(await ask("GET", "around").catch(() => []));
  }

  function choose(found, problem) {
    const address = el("input", { placeholder: "192.168.88.1", ariaLabel: say("Address of the router"), inputMode: "decimal", autocomplete: "off", required: true });
    const send = (event) => {
      event.preventDefault();
      add(address.value, found);
    };
    show(
      problem && el("small", { className: "signal", role: "alert" }, problem),
      found.length > 0
        ? el("div", { className: "options" }, found.map((one) => option(one.address, say(one.isOpen ? "Shows its graphs" : "Does not show its graphs yet"), { leads: true, onclick: () => (one.isOpen ? add(one.address, found) : explain(one.address, found)) })))
        : !problem && el("small", {}, say("None was found, but you can type its address")),
      el("form", { className: "typed", onsubmit: send }, address, el("button", { className: found.length > 0 ? "plain" : "main" }, say("Connect"))),
    );
  }

  async function add(address, found) {
    show(...waiting(say("Reading the router")));
    try {
      done((await ask("POST", "routers", { address, name: say("Router") })).id);
    } catch (problem) {
      if (problem.code === "closed") {
        explain(address, found);
        return;
      }
      choose(found, say(problem.message));
    }
  }

  /** The three things to click in the router. Its own words stay as they are there. */
  function explain(address, found) {
    show(
      el("strong", {}, say("The router does not show its graphs yet")),
      el(
        "ol",
        {},
        el("li", {}, say("Open {address} and log in", { address })),
        el("li", {}, say("In Tools, Graphing add an interface rule and a resource rule")),
        el("li", {}, say("In Allow Address of both put your home network")),
      ),
      el("small", {}, say("No account is needed here, and nothing in the router can be changed this way")),
      el("div", { className: "choices" }, button({ className: "plain", onclick: () => choose(found) }, say("Back")), button({ className: "main", onclick: () => add(address, found) }, say("Try again"))),
    );
  }

  look();
  return panel;
}
