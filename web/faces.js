/** The faces of the widgets. The page of a router is made of the same ones. */

import { el, icon, say } from "./kit.js";
import { amount, moment, percent, portName, speed, speedText } from "./words.js";

const SPACE = "http://www.w3.org/2000/svg";
const PORTS_WITH_NAMES = 5;
const PERIODS = { day: "Day", week: "Week", month: "Month", year: "Year" };
const LENGTHS = { day: "24 hours", week: "7 days", month: "30 days", year: "Year" };

/** The period of each router's large graph, for as long as the page is open. */
const chosen = new Map();

function draw(tag, properties, ...children) {
  const element = document.createElementNS(SPACE, tag);
  for (const [name, value] of Object.entries(properties)) {
    element.setAttribute(name, value);
  }
  element.append(...children);
  return element;
}

const disc = (name, tone = "", size = 22) => el("i", { className: `disc ${tone} ${size > 22 ? "big" : ""}` }, icon(name, size));

const face = (kind, ...children) => el("div", { className: `face ${kind}` }, ...children);

const mini = (shape, title, under) => face("row", disc(shape), el("span", { className: "left" }, title, under));

const stack = (...children) => el("div", { className: "stack" }, ...children);

const WHY = { closed: "Does not show its graphs", stranger: "Another device has its address" };

export const trouble = (router) => say(WHY[router.trouble?.code] ?? "Does not answer");

/** A line of peaks over time. What comes in is filled, what goes out is not drawn. */
function curve(values, width, height) {
  const top = Math.max(...values, 1);
  const x = (index) => 4 + (index * (width - 8)) / Math.max(1, values.length - 1);
  const y = (value) => height - 2 - (value / top) * (height - 8);
  const path = values.map((value, index) => `${index ? "L" : "M"}${x(index).toFixed(1)} ${y(value).toFixed(1)}`).join("");
  return draw(
    "svg",
    { viewBox: `0 0 ${width} ${height}`, width, height, class: "curve", "aria-hidden": true },
    draw("path", { d: `${path}L${x(values.length - 1)} ${height}L4 ${height}Z`, class: "under" }),
    draw("path", { d: path }),
  );
}

const axis = ({ seconds }) =>
  el("div", { className: "axis" }, el("small", {}, moment(seconds, seconds)), el("small", {}, moment(seconds / 2, seconds)), el("small", {}, say("now")));

const download = ({ internet }) => mini("down", el("b", {}, speedText(internet.down)), el("small", {}, say("Internet")));

const status = (router) =>
  mini("router", el("strong", {}, router.name), el("small", { className: router.trouble ? "signal" : "on" }, router.trouble ? trouble(router) : say("Works")));

function internet({ internet: { down, up } }) {
  const line = (bits, text) => {
    const [value, unit] = speed(bits);
    return stack(el("b", { className: "large" }, value), el("small", {}, say(text, { unit })));
  };
  return face("stack", line(down, "{unit} download"), line(up, "{unit} upload"));
}

function data({ graphs: { day } }) {
  const [value, unit] = amount(day.total.down);
  return face("stack tight", el("b", { className: "huge" }, value), el("small", {}, say("{unit} downloaded", { unit })), el("small", {}, say("in 24 hours")));
}

const day = ({ graphs, internet: now }) =>
  face(
    "wide-stack",
    el(
      "div",
      { className: "ends" },
      el("small", {}, speedText(now.down)),
      el("b", { className: "title" }, say("Internet")),
      el("small", {}, say("peak {speed}", { speed: speed(graphs.day.most.down)[0] })),
    ),
    curve(graphs.day.down, 324, 88),
    axis(graphs.day),
  );

function dial(share, title) {
  const around = 2 * Math.PI * 34;
  const arc = (part, name) =>
    draw("circle", { cx: 38, cy: 38, r: 34, class: name, "stroke-dasharray": `${around * 0.75 * part} ${around}`, transform: "rotate(135 38 38)" });
  return el(
    "span",
    {},
    el(
      "div",
      { className: "dial" },
      draw("svg", { viewBox: "0 0 76 76", width: 76, height: 76, "aria-hidden": true }, arc(1, "track"), arc(Math.min(1, Math.max(0.005, share / 100)), "fill")),
      el("b", {}, percent(share)),
    ),
    el("small", {}, title),
  );
}

const resources = ({ processor, memory, disk }) =>
  face(
    "stack",
    el(
      "div",
      { className: "dials" },
      processor !== null && dial(processor, say("Processor")),
      memory && dial(memory.used, say("Memory")),
      disk && dial(disk.used, say("Disk")),
    ),
  );

function ports({ ports: all }) {
  const isBusy = ({ now }) => now.down + now.up > 0;
  const isShort = all.length > PORTS_WITH_NAMES;
  return face(
    "stack",
    el(
      "div",
      { className: `ports ${isShort ? "many" : ""}` },
      all.map((port) =>
        el(
          "span",
          { title: portName(port) },
          disc(port.isInternet ? "internet" : "port", isBusy(port) ? "on" : ""),
          !isShort && el("small", {}, portName(port)),
        ),
      ),
    ),
    el("small", {}, say("Traffic on {busy} of {all}", { busy: all.filter(isBusy).length, all: all.length })),
  );
}

const cell = (value, name) => el("div", {}, el("b", {}, value), el("small", {}, name));

function all(router) {
  const kept = chosen.get(router.id);
  const period = router.graphs[kept] ? kept : "day";
  const graph = router.graphs[period];
  const choose = (next) => (event) => {
    chosen.set(router.id, next);
    const old = event.currentTarget.closest(".face");
    old.replaceWith(all(router));
  };
  return face(
    "stack",
    stack(
      el("strong", { className: "title" }, say("Internet")),
      el("small", {}, say("{down} download, {up} upload", { down: speedText(router.internet.down), up: speedText(router.internet.up) })),
    ),
    el("div", {}, curve(graph.down, 324, 110), axis(graph)),
    el(
      "div",
      { className: "cells" },
      cell(amount(graph.total.down).join(" "), say(LENGTHS[period])),
      cell(speedText(graph.most.down), say("Peak")),
      router.processor !== null && cell(percent(router.processor), say("Processor")),
    ),
    el(
      "div",
      { className: "periods", role: "group", ariaLabel: say("Period") },
      Object.entries(PERIODS).map(([name, title]) =>
        el("button", { type: "button", ariaPressed: String(name === period), disabled: !router.graphs[name], data: { key: `period-${name}` }, onclick: choose(name) }, say(title)),
      ),
    ),
  );
}

const hasDay = ({ graphs, internet: now }) => Boolean(graphs.day && now);

/** Each face with what it needs from the router. */
const FACES = {
  download: [hasDay, download],
  router: [() => true, status],
  internet: [hasDay, internet],
  data: [hasDay, data],
  day: [hasDay, day],
  resources: [({ processor, memory, disk }) => processor !== null || Boolean(memory ?? disk), resources],
  ports: [(router) => router.ports.length > 0, ports],
  all: [hasDay, all],
};

export const isThere = (router, name) => FACES[name][0](router);

export function drawFace(router, name) {
  const [isKnown, make] = FACES[name] ?? [];
  if (!make) {
    return face("stack", el("small", {}, say("This widget is gone")));
  }
  return isKnown(router) ? make(router) : face("stack", disc("router"), el("small", {}, router.trouble ? trouble(router) : say("No data")));
}
