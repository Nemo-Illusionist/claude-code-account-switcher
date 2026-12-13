# Changelog

## [0.26.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.25.0...v0.26.0) (2026-12-13)


### Features

* add the manager's Tauri shell, menu bar and macOS Terminal launcher ([#173](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/173)) ([0e12328](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/0e12328ca1730a3a11e1990e0c854b3e9ba23519))
* move a managed account to the Trash from the manager ([#179](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/179)) ([2b08be6](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/2b08be602f93fdfe5585dabf9af907f06e93e618))


### Documentation

* document Claude Accounts, and check it in CI on every pull request ([#174](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/174)) ([e88a1fd](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/e88a1fd35a9b20d1d7779325515b42c1ffc726ce))

## [0.25.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.24.0...v0.25.0) (2026-12-12)


### Features

* show the 5-hour and 7-day rate limits in the status line ([#228](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/228)) ([374367a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/374367a028851bd250c78999edecab01766873d2))


### Bug Fixes

* fill an empty settings.json when installing the status line ([#196](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/196)) ([dddd832](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/dddd832ca998de4b0f2e161dea619d769d5a58d3))
* load the PowerShell integration on Windows PowerShell 5.1 ([#233](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/233)) ([f2974ac](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/f2974ac8a9c014846b3959889f5384e535f4ae05))
* name session folders exactly as Claude Code does for long and non-ASCII paths ([#211](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/211)) ([bb75a55](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/bb75a553b9f9b3fb55beb9fab045a5e9cc6313a6))
* pick up a changed link in PowerShell before launching claude ([#210](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/210)) ([e80bb81](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/e80bb81a9e08efdc02dccff634f78b89490b0c0a))
* reinstall a different build of the same version instead of skipping it ([#212](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/212)) ([691a1ff](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/691a1ff470cefc3505f06376b963eafa33959330))


### Documentation

* say what the import guard's canonicalize fallback relies on ([#195](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/195)) ([b5b64e8](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/b5b64e8f2a68c5bfe755bb09b4010f87276f2f15))

## [0.24.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.23.0...v0.24.0) (2026-12-12)


### Features

* rotate a directory between several accounts by remaining quota ([#231](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/231)) ([d05fdbe](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/d05fdbe00eaa37f0ac746c93ffa3f915060b364e))


### Bug Fixes

* keep the standard account's credentials out of an auth flow run for another account ([#229](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/229)) ([14efd5e](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/14efd5eb32e6cbaf407043bc5e399511a56752cf))

## [0.23.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.22.0...v0.23.0) (2026-11-27)


### Features

* seed an account from another account, not only from ~/.claude/ ([#205](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/205)) ([092a313](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/092a313e2483d79ce84a2091eedf9215b0e97445))
* turn Claude in Chrome on for an account without a session ([#207](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/207)) ([861cca4](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/861cca461747a308614235311ee1ace4b20e4dd5))


### Bug Fixes

* install the status line into the account the session is under ([#204](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/204)) ([3bacd80](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/3bacd806749488227f52d9a9e9df073b768a7827))
* keep the shell integration working under set -u ([#206](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/206)) ([b50a274](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/b50a2748600d0c4236b13b48c601ed119f0103a4))
* stop listing a directory that could never be an account ([#203](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/203)) ([788d3cf](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/788d3cf56e0035b011d3162592cedcb34f6e4369))

## [0.22.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.21.0...v0.22.0) (2026-11-12)


### Features

* add the manager's React frontend, with every piece of prose in one typed table ([#172](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/172)) ([bb3446a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/bb3446ab4f2f1cab69b193903bb4bd3e10c6839a))
* expose a typed, secret-free account interface for GUI consumers ([#170](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/170)) ([bfa2921](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/bfa29210cb6f89cc393bb5f533c41ae434f56957))


### Bug Fixes

* count the context meter against the session's auto-compact window ([#199](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/199)) ([dda1f5a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/dda1f5adeb98db8a97c17c602586063c12a37754))
* give each writer its own staging file, and write down what the lock does not promise ([#168](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/168)) ([dbf2e15](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/dbf2e156eb478713733e5acbc80a0df70fc1f744))
* leave a settings.json that does not parse alone when installing the status line ([#177](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/177)) ([86fd6c9](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/86fd6c9ef7008b571d12b8bd8d52199922708616))
* refuse to import a directory that holds the accounts or, moved, ~/.claude ([#176](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/176)) ([342cd86](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/342cd863de5d7d04e1c39da1b5baa46c3a94d845))
* stop a modelSettings key matching a model it does not name ([#200](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/200)) ([14c2bc3](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/14c2bc305d71f0c6d3807749927fdbbb8dec33bb))
* stop concurrent writers losing directory bindings and the default account ([#160](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/160)) ([94c19a2](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/94c19a2f93deb08c442d89772d8740e15333184a))
* write a symlinked VS Code settings.json where it points ([#178](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/178)) ([91b75bb](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/91b75bb5bf2e73c2da1f78ab653aaa66507b7997))


### Refactors

* build the binary from a library of its own modules ([#169](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/169)) ([daf6275](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/daf6275bd44585cdb497013cd0ff56482461dac1))

## [0.21.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.20.0...v0.21.0) (2026-10-15)


### Features

* doctor says when one credential store is shared by every account ([#154](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/154)) ([916724a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/916724a986279d4bc56c034f2564fdfbc3df137b))


### Bug Fixes

* derive the Keychain service name the way Claude Code does ([#150](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/150)) ([1200452](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/120045256eb877704bc260cebe229ffa4be1b9fd))
* escape the install path everywhere it is pasted into generated shell ([#153](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/153)) ([267d031](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/267d031981eb563c28983d912c8eaa8b0f88a89f))
* let a missing argument reach the usage message instead of killing the shell ([#148](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/148)) ([a34120d](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/a34120d2db7c8746771f7a6abd09e7f007fd15f9))
* show the context percentage Claude Code shows, and stop the bar moving ([#155](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/155)) ([1753512](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/1753512a6076ac42549a9c4b18587a0c0280c877))


### Documentation

* say that the status line meter is the context window, not the quota ([#146](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/146)) ([f85378f](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/f85378fec9a3a8a5d9de3721affae269cabf4d91))

## [0.20.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.19.0...v0.20.0) (2026-10-01)


### Features

* fall back to Claude Code's own usage reading when the API is unreachable ([#135](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/135)) ([f80f08e](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/f80f08e7c13a3e94de85a3fb354ae0e40241d77d))
* move a removed account to the Trash instead of deleting it ([#138](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/138)) ([d35b5dc](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/d35b5dcd75fc9bdbb6fa7b4fb1c71ff75b2009be))


### Bug Fixes

* read the context window size Claude Code actually sends, and drop blink ([#142](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/142)) ([21e4401](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/21e4401077154b0214a540a64685fb4191d79828))

## [0.19.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.18.2...v0.19.0) (2026-09-24)


### Features

* report accounts where Claude in Chrome was never switched on ([#133](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/133)) ([e11743c](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/e11743ce5f385d52d4a82aa81e3350e6b2ee1926))

## [0.18.2](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.18.1...v0.18.2) (2026-09-17)


### Bug Fixes

* carry the standard account's token through import ([#131](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/131)) ([ca21fff](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/ca21fff2ed1471e457d8deb93125278c7068a8ab))
* find the standard account's token in the unscoped keychain entry ([#130](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/130)) ([eb65837](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/eb6583722d22649c419dcf6de0768f99e393fd57))


### Documentation

* link the Russian README back to the English one ([#128](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/128)) ([d540683](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/d540683dd6e5bab51c344e4d77179e1787c4ba21))
* split the README into an overview and topic guides ([#125](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/125)) ([b35abd9](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/b35abd9d60b8bfd901b07de4153c1c8472ac999a))
* tighten the guides — drop the throat-clearing, title sections by task ([#127](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/127)) ([6505c50](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/6505c50dbda41dbec94c01725fa42244a2549ae6))

## [0.18.1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.18.0...v0.18.1) (2026-09-10)


### Bug Fixes

* keep the account chosen by run in the zsh wrapper ([#124](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/124)) ([1ee308e](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/1ee308e300d554c318f1cec89987e325eb63510f))
* recognise a signed-in desktop profile in the zsh script ([#121](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/121)) ([26985ae](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/26985aed668b8790388570a99b57556d67af0c5f))

## [0.18.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.17.0...v0.18.0) (2026-09-09)


### Features

* name a desktop profile from the cli account with the same uuid ([#117](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/117)) ([5450000](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/5450000b7f476e394e211c8d0f703654ded3968b))
* resume and copy a session by the name of a live session ([#120](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/120)) ([740067c](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/740067ce623dc4045a27f761f8b00255a96a5459))

## [0.17.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.16.1...v0.17.0) (2026-09-06)


### Features

* carry plugins and their marketplaces into a seeded account ([#106](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/106)) ([6da64c0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/6da64c0874286947e82b6f9c05c91f1a907730f6))
* run the VS Code extension's agent on the account bound to the workspace ([#100](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/100)) ([9264a2a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/9264a2ae5dc761788688c0387f0b044515d3049b))


### Bug Fixes

* keep the seed tests off Windows, where they are dead code ([#104](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/104)) ([c0542ea](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/c0542ea953c252815142c334d1e4cc3fd2337c15))
* seed accounts that have a symlinked skill, agent or command ([#103](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/103)) ([51ba2e6](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/51ba2e6430fa9d141d2d46f3773a3ace2d924fc0))

## [0.16.1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.16.0...v0.16.1) (2026-08-27)


### Bug Fixes

* launch claude through Windows .cmd shims, with arguments intact ([#71](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/71)) ([a7d33ac](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/a7d33aced584ab0559661814b9a89f4f120e00cc))

## [0.16.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.15.0...v0.16.0) (2026-08-26)


### Features

* clone a profile's downloaded runtime instead of re-fetching it ([#95](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/95)) ([83289a5](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/83289a5d171d86800663f8a2d2c1279c9e2b02db))


### Bug Fixes

* refuse to sign a profile in while Claude is running ([#96](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/96)) ([2a0185d](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/2a0185d78171bfb8f61d45732d31caabc856439a))

## [0.15.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.14.0...v0.15.0) (2026-08-26)


### Features

* run Claude Desktop under separate account profiles ([#86](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/86)) ([a0b3c58](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/a0b3c5820335af8e87cf2d0b05392024092f6534))
* run desktop profiles on Windows and Linux too ([#90](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/90)) ([607ef4a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/607ef4ad664f2c441f20540676c5045568786e76))
* seed a desktop profile's MCP servers from another profile ([#88](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/88)) ([16d61c1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/16d61c175aaca2f2e23e94770fd725430a017455))
* show the account and rate-limit usage behind each desktop profile ([#89](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/89)) ([0270b56](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/0270b569647114a6390dffea09af3c964eaf628f))

## [0.14.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.13.0...v0.14.0) (2026-08-26)


### Features

* check `--resume` in the claude wrapper, with an on/off switch ([#81](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/81)) ([d250251](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/d250251c59435565dd1f5fe59b0bf83c65b77131))
* complete every command's arguments and flags ([#84](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/84)) ([cd5704f](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/cd5704f9852eee53ff876adcbd626a872f7cab89))


### Bug Fixes

* refresh the claude wrapper on update ([#83](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/83)) ([25cd47f](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/25cd47f5dce78fb88a2f52a269882be4b159c8c7))

## [0.13.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.12.0...v0.13.0) (2026-08-26)


### Features

* check cross-account copies before `run --resume` ([#78](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/78)) ([03d4fab](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/03d4fab8be3d6e43b2135ac2a0b2fdb11359679d))
* copy a session into another account ([#77](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/77)) ([3e554eb](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/3e554eb1e397c4b9215b656d0c497a2fe37c27a9))
* list Claude Code sessions across accounts ([#76](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/76)) ([63995f9](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/63995f92d9c69a86aa2cd58eef3016cdc0c46ceb))


### Documentation

* document the session commands in the Russian README ([#80](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/80)) ([798da6a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/798da6ac164a8c2f98f1e0a4d8525619ca3a5e31))

## [0.12.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.11.0...v0.12.0) (2026-08-26)


### Features

* print a passive hint when a newer claude-acc version is out ([#74](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/74)) ([48cf191](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/48cf191e96b0bfa66279d61f625ef03d2435448f))
* update accepts --version for pinning/rollback ([#72](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/72)) ([952c1c0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/952c1c06a88ffc93813d6441385cb4c6bb6b1f95))

## [0.11.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.10.5...v0.11.0) (2026-08-26)


### Features

* warn (non-blocking) when add/login duplicates an existing account ([#70](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/70)) ([f42f1ac](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/f42f1ac42161afff74f7264b06ee8cb2cd1f94e4))


### Bug Fixes

* doctor/usage fall back to the legacy Keychain entry for ~/.claude ([#68](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/68)) ([2fc3144](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/2fc3144d0abab7197f30c8a1faceb62e0988c0f3))

## [0.10.5](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.10.4...v0.10.5) (2026-08-26)


### Bug Fixes

* add/login no longer clobber the standard account's Keychain entry ([#62](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/62)) ([dde70e5](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/dde70e5d87bf990baac67137d0d782473229d13e))
* add/login strip auth env vars before claude auth login ([#64](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/64)) ([395f53f](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/395f53f619188b292dcdbc824b18ae3c6ce63f81))
* clone-settings rejects "default" with a clear message ([#67](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/67)) ([66bdf23](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/66bdf23ba3b46e40d70b41a4900478ab835e2115))
* login accepts "default" and completions offer it for login/run ([#65](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/65)) ([eb97ca9](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/eb97ca9cdb253d7db9ba58af1623a6f537225302))
* run strips auth env vars that can override the selected account ([#61](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/61)) ([cd09246](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/cd09246718de011cb74954170cf6c085c4935a7e))

## [0.10.4](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.10.3...v0.10.4) (2026-08-26)


### Bug Fixes

* run default no longer gets re-activated by the IDE wrapper ([#59](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/59)) ([91c1391](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/91c139131f4191da901c64d64b1316a1e7967ec6))

## [0.10.3](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.10.2...v0.10.3) (2026-08-25)


### Bug Fixes

* run default no longer inherits a linked account's CLAUDE_CONFIG_DIR ([#58](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/58)) ([be3b487](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/be3b48718e4645479dfa6215cdb603c9d784c28a))


### Documentation

* demo GIF, positioning and comparison sections ([#54](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/54)) ([56a1873](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/56a18737cdbdf8a8829ad13f55aae331653abadc))
* move the positioning section above Install ([#56](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/56)) ([d1fd82b](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/d1fd82b1a377876ba76869a1b97dc0dfe8bb8764))

## [0.10.2](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.10.1...v0.10.2) (2026-06-15)


### Bug Fixes

* show context-window usage in statusline instead of 5h quota ([#52](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/52)) ([b5f1db5](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/b5f1db5b21b1b2dcd6f2d105c0899d3bb82839e2))

## [0.10.1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.10.0...v0.10.1) (2026-06-12)


### Bug Fixes

* emit forward-slash statusLine path on Windows ([#49](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/49)) ([#50](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/50)) ([d09b012](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/d09b0126530b01182762a606d2fd375908c9cd49))

## [0.10.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.9.0...v0.10.0) (2026-06-10)


### Features

* add statusline command for a Claude Code status bar ([#47](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/47)) ([bdddfef](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/bdddfef982a83ddc89893736a1bcf16d9f50ee60))

## [0.9.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.8.0...v0.9.0) (2026-06-10)


### Features

* add import command to adopt an existing config dir without re-login ([#45](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/45)) ([34507ed](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/34507ed4f08ef1fcaf1b9d063a2b7aa2625ca2ea))
* add update command for self-updating from GitHub releases ([#44](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/44)) ([3208c4b](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/3208c4b337b0868621b2cbcf02be21a757643757))
* cross-reference accounts that share an identity in doctor ([#42](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/42)) ([88892db](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/88892db0688e056d1930c0ad23b37c6e232a0cc4))

## [0.8.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.7.0...v0.8.0) (2026-06-10)


### Features

* show subscription plan/tier in doctor, list, and usage ([#40](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/40)) ([99c1161](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/99c116191938e2cac3ba54777307df76c9063eef))

## [0.7.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.6.3...v0.7.0) (2026-06-10)


### Features

* add usage command for 5h / 7d rate-limit tracking ([#38](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/38)) ([935eff5](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/935eff5c2eac140755b9cc146f088a33768b3634))

## [0.6.3](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.6.2...v0.6.3) (2026-05-06)


### Documentation

* keep clone-settings help short so commands list stays aligned ([#36](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/36)) ([c50a1d8](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/c50a1d8f4024a6af464912ea90c0559120733223))

## [0.6.2](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.6.1...v0.6.2) (2026-05-06)


### Documentation

* document Windows TUI workaround for first-time account login ([#34](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/34)) ([9643dd7](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/9643dd756b28427085157f7f0596adaca4853042))

## [0.6.1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.6.0...v0.6.1) (2026-05-06)


### Bug Fixes

* **install:** join `init pwsh` output before Invoke-Expression + Windows install docs ([#32](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/32)) ([657fb8e](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/657fb8e5772c17c9e2a66842b549d2ed46f8483f))

## [0.6.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.5.1...v0.6.0) (2026-05-06)


### Features

* `-s, --seed` flag and `clone-settings` for seeding from ~/.claude/ ([#28](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/28)) ([e7e6e68](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/e7e6e681245c6e0b551cfd2b625b1b1782e32794))

## [0.5.1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.5.0...v0.5.1) (2026-05-06)


### Bug Fixes

* **install:** correct binary extension and shell detection on Windows ([#29](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/29)) ([d12c124](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/d12c12429b6cbd4f805297bbf4f722c7a98bcda8))

## [0.5.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.4.0...v0.5.0) (2026-05-05)


### Features

* `claude-acc whoami` and `doctor --json` ([#25](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/25)) ([2e93aef](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/2e93aef9c445482f159c4e60cbcce72952f1cbd4))

## [0.4.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.3.0...v0.4.0) (2026-05-05)


### Features

* cache doctor result and show email in `list` / `status` ([#20](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/20)) ([0073e3a](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/0073e3af641c3e41ba303753b0d2d74cc87b6172))
* surface ~/.claude/ standard identity in doctor / list / status / default ([#22](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/22)) ([e1ac28c](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/e1ac28c6ffadf71dd4ab3274e3298de7e4c81302))

## [0.3.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.2.1...v0.3.0) (2026-05-05)


### Features

* `claude-acc doctor` for OAuth identity audit (Phase 1 of identity-lock) ([#14](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/14)) ([eb2de28](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/eb2de28fff8dac45b2474e41b5b9fed22bcf21e3))

## [0.2.1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.2.0...v0.2.1) (2026-05-05)


### Documentation

* migration guide between Rust and shell distributions ([#11](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/11)) ([82226a1](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/82226a1ae4ed914d3b0070835ed934b0e3f8a2bd))

## [0.2.0](https://github.com/Nemo-Illusionist/claude-code-account-switcher/compare/v0.1.0...v0.2.0) (2026-05-05)


### Features

* add `claude-acc run <name>` to shell version ([#6](https://github.com/Nemo-Illusionist/claude-code-account-switcher/issues/6)) ([1052812](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/10528122466cb55534d1dd4ee409289925cbe5f3))


### Refactors

* single entry point claude-acc with subcommands and tab completion ([638881c](https://github.com/Nemo-Illusionist/claude-code-account-switcher/commit/638881ced4d13c980bec807873b47c3a50b1fba5))
