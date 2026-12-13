# Workflows for Mozaic

A [Mozaic](https://github.com/autumn-air/mozaic) extension where you make workflows with forms. Pick when a workflow starts: by hand, on a schedule such as weekdays at 07:00, or when a fact is recorded, such as a failed command or a new todo. Then add up to five steps. A step prompts your agent in a terminal the workflow keeps, sends a request that any installed extension offers, or raises a signal in your Inbox.

## Install

Add the three extensions it listens to first, because Workflows builds against them and uses them to start workflows:

```
mozaic ext add https://github.com/dgoings/mozaic-schedules
mozaic ext add https://github.com/dgoings/mozaic-todo
mozaic ext add https://github.com/dgoings/mozaic-workbook-board
mozaic ext add https://github.com/dgoings/mozaic-workflows
```

Mozaic builds it, shows what it can do, and asks before adding it. Read the Needs section first: it needs the dgoings/mozaic fork of Mozaic for now.

## What it adds

- A **Workflows** app in the left sidebar: your workflows, an editor for the one you pick, its last runs with Open thread beside each, its saved versions, and a Removed list.
- Tools your agents can call: `workflows`, `runs`, `save`, `switch`, `run-now`, and `triggers`.
- A setting, `prompt-timeout-minutes` (30 unless you change it): how long a prompt step waits for the agent's turn to finish before the run fails.
- Facts for each workflow saved, switched, removed or run, and for each step of a run.

## What it can do on your Mac

- It runs `/bin/date` to read this computer's time zone, and nothing else.
- It writes each saved workflow as JSON to `workflows/<id>.json` in Mozaic's config folder, and reads such a file back when you import one. A file must be under 256 KB.
- A prompt step prompts the agent in a terminal: the one the workflow used before, or one already open in the folder you name. If there is none, it opens a workspace called Workflows with a terminal in that folder. If a Workflows workspace already exists without such a terminal, the step fails and asks you to open one. A request step sends the request you named to the extension that offers it, so what it can do on your Mac is what that extension can do.

## How workflows behave

- A workflow has up to 5 steps, which run in order and stop at the first one that fails. You can keep up to 50 workflows. A name is at most 80 characters.
- Every save makes a new version, and up to 30 are kept so you can restore an earlier one. A removed workflow waits under Removed (up to 20) until you restore it.
- The latest 20 runs of each workflow are kept. A run keeps only the size of what another extension answered, such as `answered 120 bytes, not kept`. The exceptions are the agent's last reply, cut to 1 KB, and replies of Workflows and Attention. What you put in a workflow, and what a request answers, still stays in Mozaic's event log.
- A step can use placeholders: `{{fact.<path>}}`, `{{event.stream}}`, `{{event.at}}`, `{{now}}`, `{{workflow.name}}`, and `{{steps.<n>.reply}}`.
- You can start a workflow from these facts: a schedule firing, an agent turn finishing, a terminal command finishing, a git branch changing, a signal raised, a todo added or done, and a workbook task moved. A fact trigger can have up to 3 conditions on the fact's fields. Run now starts any workflow, even one that is off.
- A workflow that starts by itself, from a schedule or a fact, may only send requests that add or note things: `deckard:todo/add`, `mozaic:attention/raise`, `mozaic:file/append`, `deckard:memory/remember`, and `deckard:workflows/run-now`. Nobody watches when it starts, so Workflows refuses to save one with any other request. It can't send `save`, `switch`, `remove`, `restore` or `import` of Workflows at all.
- For a `mozaic:file/append` step in such a workflow, the path must be written out in full, with `{{now}}` the only placeholder in it, and no part of it may start with a dot. A `deckard:memory/remember` step there can't use `{{fact.<path>}}`, so words someone else wrote aren't kept for your agents to read later. A trigger fact lists which of its fields carry text someone else wrote, such as a todo's text or a branch name.
- A fact trigger is refused when one of its steps records facts of the extension whose fact starts it, such as a `deckard:todo/add` step on a `todo-added` trigger, a signal step on a `signal-raised` trigger, or a prompt step on an agent or terminal trigger, since it would start itself.
- Starts are capped. A run that starts while another is running waits, up to 3 waiting and the rest skipped. A workflow that starts more than 6 times in a minute is paused, and so is one that prompts its agent more than 6 times in an hour without you, or whose agent doesn't finish a turn while nobody is watching. A paused workflow says why in the app until you switch it on.
- A run still open when Mozaic restarts is marked interrupted and never run again.
- A schedule trigger sets a schedule named `workflow-<id>` in Schedules, which turning the workflow off or removing it removes.

## Needs

- **Schedules, Todo and Workbook board.** Add them before Workflows, with the three `mozaic ext add` commands above. Workflows reads their WIT when it builds, to know the schedule that fires, the todos added and done, and the tasks moved, and it sets its schedules through Schedules.
- **Memory** is optional. It is used by name: a workflow step can send `deckard:memory/remember` only if you have added [Memory](https://github.com/dgoings/mozaic-memory).
- **The [dgoings/mozaic](https://github.com/dgoings/mozaic) fork, for now.** Plain Mozaic doesn't have what Workflows uses:
  - In the extension SDK's reactor crate (`mozaic-reactor`), `request_named` and `query_named`, which send a request or a query when you only know its stream and type as text. A request step needs this.
  - In the agent extension, version 0.14.0 of its interface, where plain Mozaic has 0.13.0. A prompt step uses its `choose-provider` request to pick the provider you name, and Workflows imports agent's 0.14.0 requests, queries and facts.

## Develop

Clone this into your extensions folder (`~/.config/mozaic/extensions/workflows`) next to `schedules`, `todo` and `workbook-board`, then:

```
mozaic build     # builds folds.wasm and reactor.wasm here
mozaic test      # builds, then runs the tests
```

The tests load `schedules` from the folder beside this one, so it must be there and built. Run them with `MOZAIC_SDK` pointing at a checkout of the [dgoings/mozaic](https://github.com/dgoings/mozaic) fork.

## License

Apache-2.0, the same as Mozaic.
