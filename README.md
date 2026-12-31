# Comline examples

Example Comline packages. The [playground](https://github.com/ComlineProject/playground)
offers them from its **Examples** menu, with protocols you can wire up and drive
in the simulate view, and each one builds with the CLI too:

```sh
cd keyvalue/package
comline package build
comline generation
```

## Layout

```sh
<id>/
  meta.json         { title, description, entry }
  package/
    config.idp      the package's name, id and languages
    src/
      <entry>.ids   the primary file (namespace = its stem)
      **/*.ids      any further files it `use`s
```

## Adding an example

Add a directory with a `meta.json` and a `package/`. Take the `config.idp` from
`comline package new`, not from another example: its `id` has to be unique. The
`description` says what the example shows, for any reader.

The playground keeps its own menu: which examples it offers, in what order, and
what to try with each. To offer a new one, move the playground's
`comline-examples` pin and list it in
[`app/src/examples.ts`](https://github.com/ComlineProject/playground/blob/master/app/src/examples.ts).

The playground reads only the `.ids` files, never the `config.idp`. So a setting
a schema needs goes in the schema's own `settings` block, as in
[`chat`](chat/package/src/chat.ids).

CI compiles every example both ways, as a package and as the playground does,
and fails on any error. To run it locally:

```sh
cargo run --manifest-path .github/check/Cargo.toml -- .
```

## Consuming it

A git dependency, with no registry and nothing to build:

```jsonc
"comline-examples": "github:ComlineProject/examples#<sha>"
```

It installs each example's `meta.json` and `package/`, laid out as they are here.
