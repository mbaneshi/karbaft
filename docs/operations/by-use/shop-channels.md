# Shop and channels by use: dev against train/3

**Verdict: shop the same; channels the same but for one new field.** Old `dev` `c014ad5f6` (batch 2 in), new `train/3` `517e2ecf4`. Each side its own checkout and target, files touched. Made-up data, fixed seeds, nothing sent: messages only reach the outbox table.

| | Lines | Differ |
|---|---|---|
| shop | 10,111 | 0 |
| channels | 16,555 | 614, all the added field `contacts_on` of a conversation's answer (`a522571a9`); without it 0 |

## The programs (SHA-256)

| | old | new |
|---|---|---|
| shop | `c5ee1d1c373ac7b2bb209cdba810cf325fb4b842f6e382b319164e627cd29c5a` | `efaa56634c7ec8eaf6f34ff3afdddf8044b9089f75bede0ea4ee15fc129fddbc` |
| channels | `9972c647e916e5d5cbedf2bbcdb0b21df565dd74c5ad5c0c03e8522cf049acd9` | `8d1bcab290ed862171d41b3d6de0248c8c863745c273336da02d11e980e80a6f` |

## Planted faults on the new side

- shop, the owner not told of a purchase request: 9,629 lines differ.
- channels, a contact who said stop not checked on a reply: 15,997 lines differ.

## How often the cases came

Shop: 389 visitor orders taken (867 refused), 87 claims from the page, 313 claim notes, 136 purchase requests taken (498 refused), 307 stock changes, 109 cancels, 36 deletes, 44 erasures; money closed only 6 times.
Channels: 48 sends and 81 replies went through; do-not-contact 1,176, needs a started chat 396, no consent for marketing 188, opt-out line missing 209, quiet hours 112.

## Not asked

- Two calls at once; HTTP forms and their rate limits (the field limits are asked, the server's limits are not).
- Channels with the crm module off; a customer's message arriving (threads are seeded); delivery by a provider.
- Agents and more than one language.
