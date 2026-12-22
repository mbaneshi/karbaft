# The daily finder

It puts a few new businesses on your desk each day, so that you do not have to start
a search by hand. It is **off** until you switch it on.

## What it does each day

1. Asks the open map (OpenStreetMap, one server) once for each trade you listed.
2. Keeps what is new or changed since the last run, in the cities you listed.
3. Takes at most your daily number, those with a landline first.
4. Looks at the first page of the site of those that have one.
5. Files each one on the desk as a deal at the first stage.

## What it never does

- It never contacts anyone: no message, call, text or email.
- It never calls an AI model.
- It never takes more new businesses in a day than your limit.
- It never keeps a mobile number.

## What you see on the desk

On the sales desk, open a deal ("چرا و بعد چه"): where the business was found and
when, the map's licence line, one sentence about its site, and what is still missing
(phone, website, address, a person's name). Expect most to lack something: the map
rarely has a number or a website.

You choose the next step there; the finder never does. "مناسب نیست" asks for a few
words and marks the business rejected, so it is not found again. Choosing another
step takes that back.

## Switch it on

Copy `tools/lead-scout/schedule/finder.example.json` to `/etc/karb/finder.json`, list
your trades and cities, set `per_day` and `"enabled": true`. Copy the two
`daily-finder` files from `schedule/` to `/etc/systemd/system/`, check the paths, then:

```bash
sudo systemctl enable --now daily-finder.timer
```

Trades: `dental`, `salon`, `law`, `mobile-shop`, `restaurant`, `handicrafts`,
`surveying`, `engineering`.

## Stop it

Set `"enabled": false`, or:

```bash
sudo systemctl disable --now daily-finder.timer
```

If the map refuses it three times in a row it stops asking by itself. The run fails
and says why in one sentence (`journalctl -u daily-finder`). To start again, remove
`stopped` from `/var/lib/karb-finder/state.json`. The desk does not show this yet.

## The first contact

After you save a next step on a deal, open it again: under "اولین تماس" is a prepared
message with the business's name, the one thing missing on its site and, if you listed
one, the address of a sample. Change it as you like, copy it, send or say it yourself,
then press "خودم فرستادم". That writes who, when, which way and the exact words, and
sets the day to follow up. **The program sends nothing**, now or later. A business
that said no or is marked "تماس نگیرید" shows no box.

The texts are yours to edit (growth assets tagged `first-<trade>`). Load the starting
set once:

```bash
karb pack apply --config <site.toml> --pack sites/first-contact
```

To list a sample for a trade, add a growth asset of kind "صفحهٔ فرود", tag
`sample-<trade>` (for example `sample-dental-clinic`), with the address as its text.
