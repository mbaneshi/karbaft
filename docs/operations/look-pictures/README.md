# Five looks, before and after

Session 15, for the founder's choice. Shipped dental pack, invented text. Before and after of each look come from one
program, one machine and one browser. `side-by-side-*`: before on the left, after on the right.

| Look | Built from | Visible at a glance, without knowing what to look for? |
|---|---|---|
| badge | `25bc54dc2` | **Yes.** Numbers in filled circles, a filled sticker, an outlined "جدید". |
| mode | `1907a5029` | **Yes.** The whole page is dark. The visitor's own dark/light switch disappears. |
| textfill | `7f56a393f` | **Yes.** The heading runs from navy to purple, and a row of colour choices appears. |
| shadow | `4f5341f7b` | **Partly.** The hard shadow yes. Soft and deep only when compared side by side. |
| connector | `5d3330356` | **No.** A thin grey line beside or above the cards. It does not touch them, so it reads as a border, not as steps. |

## Know before choosing

- **mode:** the booking button in the pinned dark picture has pale text on amber, contrast 1.83 (4.5 is the usual
  minimum). v0.18.37 in a dark browser gives dark text on that pack's button, so check this again when the branch is
  brought up to date.
- **shadow:** the script turns motion off, so its "pointer on the box" picture was identical to the plain one. I took
  `after-hover-deep-*` again with motion on: the box grows a little. The boxes named "زیرخط" and "نوار" show nothing
  under the pointer, because those two effects mark links and the sample boxes hold none.
- mode and connector stand on an older version, so their header, colours and font differ from the other three. That
  is the version, not the look.

## How they were taken

`look-pics.mjs` from each branch, on a throwaway copy with two changes: the installed Chromium's path, and for mode and
connector the `serve-proof.mjs` of `pic-shadow` (theirs does not know the dental pack). Nothing was changed in the branches.
The pictures are on this branch and not on `claude/look-pictures`: this session may push only here.
