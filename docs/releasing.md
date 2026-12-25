# Releasing vtium-config

A release starts with a tag that the maintainer signs. A workflow makes the files, attests them and attaches them to a draft. The maintainer publishes the draft. No step runs on its own before the tag, and the files, their names and these steps are the ones [vtium's releases](https://github.com/vtium/vtium/blob/main/docs/contributing/steering.md#from-stage-to-release) use.

## What a release holds

| File | What it is |
|---|---|
| `vtium-config-VERSION.tar.gz`, `.zip` | The source at the tag |
| `vtium-config-VERSION-vendor.tar.zst`, `.sha256` | The source of every crate it builds with, vtium's own among them, and vtium's license files |
| `vtium-config-VERSION-dependencies.tsv` | Each of those crates with its version, source, license and checksum |
| `SHA256SUMS` | The SHA-256 of each file above |

Unpack the vendor archive over the source, and `make build` and `make install` need no network. The tests still need vtium's repository.

## Rehearse a release

A rehearsal makes the files of a branch, builds vtium-config from them, and publishes nothing. Anyone who can write to the repository can start one:

```sh
gh workflow run release-vendor.yml --ref BRANCH
```

`make release-files-check` does the same on your own machine, for the commit that is checked out.

## Make a release

vtium's release comes first, because vtium-config is released against one. The examples use the version 0.1.0-alpha.19.

1. Open a pull request that prepares the release, and merge it into main once its checks pass:
   - Pin the released vtium with `make pin REVISION=<the commit of vtium's tag>`. `make release-pin` checks the pin.
   - Set the version in `Cargo.toml` and the day in `crates/vtium-config-man/src/main.rs`. Then run `cargo update --workspace`, which writes the version into `Cargo.lock`, and `make man`.
   - Write the release notes in `docs/releases/0.1.0-alpha.19.md`. Give links their full address, because GitHub shows the same text on the release.
2. Rehearse the release on main, as above, and wait until the run passes.
3. Sign the tag on main's merge of that pull request, check it, and push it:

   ```sh
   git tag -a -s -m "vtium-config 0.1.0-alpha.19" v0.1.0-alpha.19 <commit>
   git tag -v v0.1.0-alpha.19
   git push origin v0.1.0-alpha.19
   ```

4. Save the draft, with `--prerelease` for a pre-release:

   ```sh
   gh release create v0.1.0-alpha.19 --draft --verify-tag --prerelease --title "vtium-config 0.1.0-alpha.19" --notes-file docs/releases/0.1.0-alpha.19.md
   ```

5. Start the workflow on the tag:

   ```sh
   gh workflow run release-vendor.yml --ref v0.1.0-alpha.19 -f draft=true
   ```

   It stops before it builds anything unless the maintainer's key signed the tag, the tag matches the version in `Cargo.toml`, its commit is on main, and the pin is a published release of vtium. If it fails for another reason, start it again. It replaces the files that it attached.
6. Read the draft and publish it. The workflow then checks the published release once more.

## Check a file of a release

GitHub's attestation says which workflow made a file, from which tag and commit:

```sh
gh attestation verify vtium-config-0.1.0-alpha.19.tar.gz --repo vtium/vtium-config \
  --signer-workflow vtium/vtium-config/.github/workflows/release-vendor.yml \
  --source-ref refs/tags/v0.1.0-alpha.19 --deny-self-hosted-runners
```

`--source-digest <commit>` also ties the file to the commit you expect. `sha256sum --check SHA256SUMS` compares every file with the list, which is attested too. To check the tag itself, use the maintainer's public key in `tools/release/allowed_signers`:

```sh
git -c gpg.ssh.allowedSignersFile=tools/release/allowed_signers tag -v v0.1.0-alpha.19
```
