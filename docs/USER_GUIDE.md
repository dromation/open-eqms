# Open-EQMS 0.1.0-alpha: user guide

Open-EQMS is a pre-alpha demo. It is not production-ready, certified or compliant. Use it to
look, try and give feedback, not to keep records you depend on.

## Guidelines in the program

Press **Guide** (the top bar of the window, or the header of a browser page) to read about the
page shown: what it is for, the steps of the work and what each button asks for. The page
**Guidelines** in the menu lists all pages.

## Project documents

The page **Project documents** (menu Project documents) makes the documents of a project from
built-in templates and the records you entered, and saves them in a folder with one subfolder
for each phase (`00_Project_Management` to `05_APQP_Improvement`). A document is a text
(`.md`) or a register (`.csv`), each with a PDF of the same content. **Make all documents**
writes all 16; click a document to see what it holds and press **Make this document** for
that one. The state says *up to date* or *out of date* (records changed since the file was
made). The same from the command line: `make-documents [<document-id>] [--folder=<folder>]`;
the folder is `project-documents` beside the project file when none is named. The documents
carry no date of the day, so making them again gives the same files.

**Official forms.** Every document the program makes is an official form with a block of
document control at the top (text and PDF): the form code, the title, the QMS process, the
revision, the issue date, the revision date, who issued, reviewed and approved it, and its
status. The block is read from the records, never written by the template and never from the
clock of the day. Press **Register forms** (`register-forms`) once: each form gets a controlled
document record on the *Documents* page with its code (`FRM-PD-nn` for the documents of a
project, `FRM-PP-nn` for PPAP), revision A, status draft and the usual QMS process (change it
with *Correct record*, field *QMS process*). Then record what happens as it happens: a
revision on *Document control & revisions* (revision, date, author), a review or approval on
*Review, approval & publication*, the status on *Documents*. Each of these is a recorded
command with its place in the history, so the block can always be traced. The first revision
date is the issue date, the latest the revision date. A form with no record says *not
registered*. Registers saved as `.csv` stay pure data: their block is in the PDF and the
index (`Document_Index.csv`) lists form, revision and status.

**Layouts and views.** Besides the table, any page can be shown in another form: the page
*Layouts & views* (or the button *Layouts* on a page with records) offers a summary (counts by
status, type or level), cards, a record sheet with lines to sign and date, a board (a table for each
value of a status), a cross table of two columns, a checklist with OK and not OK, and a compact
list. *New view* saves a layout with a filter (a column and the value it contains), a group and
a second column; it is laid out anew from the records every time. The PDF report of the page is
the layout, so a sheet or a checklist can be printed for a review or an audit. The same layouts are
in the window and in the browser.

**Analyses (methods of engineering, research and market work).** The page *Analyses* (or the
button *Analyses* on a page with at least three records) works out the table of any page with a
method: *Describe the numbers* (count, mean, spread, smallest, middle, largest, values far outside),
*Do two columns go together* (the straight line, r and its p), *Compare groups* (F, its p and eta
squared), *Line through several columns* (coefficients with their p, R squared),
*Main effects* of a two-level experiment, a *Priority matrix (QFD)* (importance times relation
for each characteristic), a *Tolerance stack* (worst case and statistical range), a *Weighted decision matrix* (`Cost:-2, Quality:3`, a
minus meaning lower is better), a *Pareto / ABC* and *Shares and concentration* (HHI). *New run*
saves a method with its columns, weights and filter; it is worked out anew from the records every
time. Every result lists the records it was worked out from, each a link, and says how to read it
and what it does not say: a reading of the records is never a proof of a cause.

**Traceable reports.** The foot of every page of a report or a made document says what it was
made from, the position of the records at that moment and a check of the pages: for example
`Trace: report page :: claims :: - | records 812 | check 3f2a9c0155d1e8aa`. `verify-report <file.pdf>`
replays the journal up to that position, makes the report again and says whether the file is
exactly that report, byte for byte, and whether the records have changed since. A file that was
altered, made by another program or made before reports were traced is said so.

**Engineering practice.** The page *Guidelines* holds, above the list of pages, a table of
rules of good engineering practice in general words (requirements, one chain from need to control,
design for manufacture, tolerances, risk before release, gauges before control, capability,
verification and validation, reviews, change control, transfer, medical device design controls,
equipment and measuring devices, lessons learned), each with the pages where the work is done.
It is a guide, not a requirement of any standard.

**Medical device file.** `make-medical-file [--folder=..]`, or *Make medical device file* on
*Project documents*, makes twelve documents from the records, by the clauses of ISO 13485 and
ISO 14971: device description and intended use, design and development plan, design inputs and
outputs, risk management file, design verification, design validation, design transfer, design
changes, device master record, equipment and measuring devices, labelling, packaging and
traceability, complaints and post-market surveillance. Each is an official form (FRM-MD-01 to 12,
registered by *Register forms*, with the QMS process and the control block) as a text and a PDF, with
`Medical_Index.csv`. They show what is recorded, and what is not; they do not say the device
conforms.

**Records of a part.** The documents of a PPAP submission and the package for a supplier hold the
records of the whole project, unless records are linked to the part. `link-part <part-id-or-number>
<record-id> ...` links records, and `link-part <part> --page=<page-id>` every record of a page
(for example `--page=drawings`); the links are records on the page *Part scope*. The documents
of that part then hold the linked records and the records that refer to them (a failure mode of
a linked design element and the actions on it), to a depth of four steps; the command says
how many records that is. A part with no link gets everything, as before.

**A released form is revised, not corrected.** *Correct record* on a controlled document whose
status is `released` is refused, and says what to do: set the status `in_review`
(`set-record-status <id> in_review`), record the revision and its review and approval, correct
what changed and release it again. Journals written before the rule still open.

**Approving a submission.** *Submission result* refuses `approved` while the level asks for
documents that are neither given (*Set element*, file) nor made from the records by *Make PPAP
documents*; it names them. Set the result `interim` meanwhile. A journal written before this
rule still opens: the rule is of what is entered now.

**PPAP documents.** On the PPAP page show a submission and press **Make PPAP documents**
(or `make-ppap <submission-or-part-id> [--folder=<folder>]`). For each of the 18 elements the
level asks what is to be submitted, retained or defined by the customer. A file given for an
element (*Set element*, `--file=`), ours or a foreign one such as a supplier's, is copied
into `Provided`; otherwise the document is made from the records, as a text with a PDF, in
`Submit_to_customer` or `Retained`; the Part Submission Warrant is made from the submission
itself. `PPAP_Index.csv` says for each element where its document comes from or what is still
to bring, and `PPAP_<submission>_Binder.pdf` holds what is to be submitted in one PDF.

**For a supplier.** A supplier who makes a part and submits it by PPAP is handed the documents
it needs, and asked for the 18 PPAP elements back. Enter the part and its submission on the
PPAP page, click the submission in *Packages for suppliers* and press **Make supplier
package** (or `make-supplier-package <submission-or-part-id> [--folder=<folder>]`). The folder
holds the requirements, drawings, bill of materials, process plan, control plan and test plans
(each with a PDF), `Cover_Note.md`, `Handover_List.csv` and `Return_List.csv` (the 18
elements and what the level asks of each). The FMEAs stay with the maker.

## 1. Start

Unpack the zip anywhere and double-click `open-eqms-desktop.exe`. Nothing is installed.

- Your records are kept in the file `open-eqms-demo.journal`, and the window setting in
  `open-eqms-desktop.settings`. Both are made in the folder the program is started from, so
  start it from a folder you own (not from inside the zip, not from `Program Files`).
  *Settings* shows the full name of the file. If it cannot be written, the program says so
  and enters nothing.
- To keep the data elsewhere, set the variables `OPEN_EQMS_DEMO_JOURNAL` and
  `OPEN_EQMS_SETTINGS` to full file names before starting.
- Delete the journal to start from nothing; copy it to take your records along.
- Open one window per journal. If another program (a command line, say) adds to it while the
  window is open, *Refresh* reads it again; until then the window refuses to write, so that
  nothing is mixed up.

## 2. The window

The window starts in the **easy view**. The top bar has:

| Button | What it does |
|---|---|
| **Home** | The home page: what needs attention now, most severe first. In the easy view it is the first area (the same list); in the full view it is the Command center page, with the findings of every menu area. Click a row there to go to the page that explains it. |
| **Simple view / Full view** | Switches between the easy view and the full view. |
| **Settings** | How friendly the window is (see section 5). |
| **Container** | Save the data as a copy, or open another copy. |
| **Browser** | Shows the same data in your web browser, on your computer only, and does the same things: the same buttons, the same forms and the same command box as the window. |
| **Search**, **Past state** (full view) | Find a record by its identity or exact name; look at how things were at an earlier point in the history. |

The window opens no larger than the screen it opens on. When it is narrower than 1500 pixels
(a small or enlarged screen), the buttons at the top show their pictures without words (rest
the pointer on one to read what it does), and the columns are narrower. In a low window the
full view leaves out the cartoon, and the buttons on an object's card stand two to a line. A
name or title that is cut shows whole under the pointer. The smallest size is 1100 by 620.

## 3. The easy view

Ten areas, one large button each: **Home, Risks, Machines, Production, Maintenance, KPIs, SPC, MSA,
Claims, Activity**.

1. Press an area. A list of its records appears; type in **Find** to narrow it.
2. Click a line. Below the list the line is explained in plain words, with charts where there are some.
3. Press a task button (for example *New claim*, *Record value*, *Close claim*). A form opens;
   choices are made from pictures where the answer is one of a few. The button that is
   filled in blue is the step that usually comes next.
4. Confirm. The change is recorded in the journal; nothing is changed without that.

Starting from nothing: **Machines**, *New machine*; then **Production**, *New order*. For risks:
**Risks**, *New item* (a part or process and what must be right on it); its first measured
value is then entered in **SPC**, *Record value*, or read from a gauge with *Measure*
(see *Measuring with a gauge* below).

What each area is for:

- **Home**: what needs attention now, most severe first, in plain words. Pick the area it names to deal with it.
- **Risks**: failure risks with causes, prevention, detection and controls, and the actions that follow.
- **Machines, Production, Maintenance**: equipment, production orders and their reports, and maintenance work.
- **KPIs**: indicators with targets, and what is off target. Press *Set target* to change one.
- **SPC**: measured values of a characteristic, with the capability (Cp, Cpk, Pp, Ppk) and a warning when the
  running Ppk is falling towards not capable, before the limit is broken. A value typed
  wrongly is taken out with *Wrong value*: pick it in the list, say why. It stays in the
  history, marked as wrong with the reason, and is counted no more; if it was the latest one,
  the value before it is the current value again. The page lists the recorded values with the
  number of each and its point on the chart, so a signal can be traced back to what was typed.
  In the command box: `mark-value-wrong <assignment> <number> --reason="..."`.
- **MSA**: studies of how good a measuring device is.
- **Claims**: a customer claim worked through ten steps (information, drawing, charts, receiving the part,
  visual check, measuring, why, actions, 8D, close), with causes, the team and the lessons. A claim is
  closed only when its steps are done and the lessons are written. A claim with a large cost
  asks for a deeper analysis.
- **Activity**: the activity graph of the line, event by event: what was made and what was scrapped, which
  activities stand out in scrap, which kinds of activity go with scrap, and where the share of scrap is going.
  *Trace to claim* ties the activities of a period to a claim; the claim page has an *Activity graph*
  button back.

## Measurements from a file (Q-DAS / AQDEF)

A measuring machine or an SPC program can write its results as a `.dfq` file. Take it in with
**Import measurements (Q-DAS .dfq)** in the Container menu of the window, on the import page of
the browser, or with `import-aqdef <file.dfq>` in the shell.

- The part, the characteristics, their unit and limits are made when they are not there yet.
- Every value is recorded like a value typed by hand, with its day, so the SPC page counts it.
- Taking the same file in again adds only what is new in it.
- A characteristic already recorded in another unit is left out: nothing is converted.
- Values with an attribute other than 0, and characteristics judged by attributes, are left out
  and counted in the message.
- The gauge, operator and machine written in the file are not read yet, and `.dfd`/`.dfx`
  pairs are not read.

The reader has been tried on files made for its tests, not yet on a file from a real machine.

## Measuring with a gauge

A gauge connected through a USB input tool (Digimatic and the like) types its reading like a
keyboard and presses Enter. No driver is needed.

1. Once: register the gauge with **New gauge** (**SPC** or **MSA**). Give how often it is
   calibrated and when next, if it is.
2. In **SPC** press **Measure**. If no line is picked, you are asked what is measured.
3. Choose the gauge and check the day. The cursor stands in the large **Reading** field.
4. Press the data button on the gauge for each part (or type a value and press Enter). Each
   reading is recorded at once, the field empties, and the next one can follow. **Done** closes.

The sheet says whether each value meets the requirement. `+012,50 mm` is read as `12.50`; a
reading in another unit than the characteristic's (inches for millimetres) is refused: set the
gauge to the right unit. A gauge that is out of service or past its calibration on that day does
not stop you; the value is recorded with a caution.

If a gauge turns out to be wrong, open it in the full view: its card lists what was measured
with it, how many values and between which days. Single wrong values are taken out with *Wrong
value*.

In the command box: `record-value <assignment> <value> --gauge=<id> --date=YYYY-MM-DD`.

### A gage study read from the gauge

In **MSA** press **Measure study**. Say what the study is called, which gauge, how many
appraisers, parts and trials (the usual study is 3 x 10 x 3) and, if you like, which control's
gauge it is: the unit and the tolerance then come from its requirement. The screen says whose turn
it is (*Appraiser 1 - Part 5 - Trial 1*); press the data button of the gauge for each. Every
appraiser measures every part, then the round is repeated. *Take back* removes the last reading
to measure it again. When every reading is in, press **Save study**: the study is recorded at
once, with its figures on the MSA page. Nothing is recorded before that, and a study that is
closed (or a program that ends) before it is saved is lost.

### A type 1 study: the gauge alone

Before a gage study, check the gauge itself against a reference part of known size. In **MSA**
press **Type 1 study**. Say which gauge, the value of the reference part, how many readings
(usually 50, at least 25), and the tolerance of what the gauge is to measure (or the control,
whose requirement gives it). Then measure the same reference part again and again and press
**Save study** at the end.

The MSA page shows **Cg** (does it scatter too much?), **Cgk** (is it also off the reference?),
the bias, and the readings against the band the gauge may use. Both must reach 1.33. The
convention used is: the gauge may take 20% of the tolerance with six standard deviations.
Companies differ, so compare it with yours before relying on the verdict.

### Which part was measured

In the measuring window or page there is a **Part / batch** field: a serial number, lot or order
number, typed or read with a barcode reader. It is optional and stays filled for the readings that
follow, until you change it. The list of values and the SPC page show it, and the card of a gauge
lists the parts and batches measured with it, so that you know what to check again if the gauge
turns out to be wrong. In the shell: `record-value ... --sample="LOT 7/26"`. A measurement file
brings its part identity (K0014) or batch number (K0006) with it.

### An attribute study: OK / not OK inspection

For checks without a number (visual inspection, a go / no-go gauge). In **MSA** press **Attribute
study** and say how many appraisers, parts and trials (usual: 3 x 30 x 2, or 50 parts as in the AIAG
example). Take good and bad
parts, and include borderline ones.

1. First say for each part what it really is (**OK** or **Not OK**). Whoever leads the study does
   this; the appraisers do not look.
2. Then each appraiser judges every part; the round is repeated for each trial. In the window the
   keys **O** and **N** work too. Only the last answer stays on the screen.
3. Press **Save study**.

The MSA page shows the share of parts everyone judged right, bad parts passed (misses), good
parts rejected (false alarms), each appraiser's figures with kappa, and which parts were judged
wrongly by whom. The limits are those of the AIAG MSA manual: acceptable from 90% effective with
at most 2% misses and 5% false alarms; marginal from 80% with at most 5% and 10%.

The parts are asked in the order 1, 2, 3, so number them out of the appraisers' sight and hand
them over yourself.

A Cpk or Ppk from fewer than 100 single values (25 subgroups) is marked **preliminary**, and a
gage study with fewer than 10 parts and 3 appraisers is marked as a **small study**.

## Measurement reports as PDF

Three reports, each with lines to sign on:

- **PDF report** (on the SPC and the MSA page) asks which study or characteristic, the line you
  picked first. A characteristic gives its requirement, capability figures and charts, every
  recorded value with day, part and gauge (values marked wrong are shown as such), and the gauges
  used, including how many values were taken after their calibration was due. A study gives its
  result and every reading as it was taken.
- **Batch report** (on the SPC page, once a part or batch was named) gives everything measured on
  one part or batch: a line per characteristic with smallest, largest and how many are outside,
  then every value.

The report says "all values meet the requirement" only when every counted value can be judged and
does. In the window the file is written into the folder `reports` beside the container and opened;
in the browser it is downloaded. In the shell: `report record <id>` and `report batch "LOT 7"`;
without a name each lists what there is.

A batch report holds what was measured, not what should have been: a characteristic that nobody
measured on that batch does not appear in it.

## Reports for the management

The **Container** menu (and the *Reports* part of a page in the browser) has *Report: for the
management* and *Report: slides*. The first is a PDF with a cover (the figures at a glance and
the state of the records), the contents with page numbers and a section each for the key
indicators, risks, claims, operations, sales, finance, cost of quality and projects, with the
first rows of their tables and their charts. The slides are the same sections on paper on its
side, one slide for each, with the cards in big figures. Nothing is estimated and no date of
the day is written in: the same records give the same report. From the command line:
`report management --notes="..." --file=report.pdf` (the notes come on the cover) and
`report slides --file=slides.pdf`.

**Sales**: *Prospects* are the companies that may become customers (source, next step, next
contact); *Make a customer* turns one into a customer with its code. *Sales overview* counts
prospects, open and won leads, the share won and the open quotations.

Not every talk needs every section. *Report: choose the sections...* (Container menu; in the
browser *Report or slides: choose the sections* under Reports) lets you tick what goes in. From
the command line: `report management --sections=claims,finance`.

## Mail and messages

*Import e-mail* (Container menu in the window, the import part of a page in the browser) brings
in a message (`.eml`) or a mail export (`.mbox`); from the command line `import-emails <folder>`
reads every `.eml` and `.msg` of a folder and of the folders in it (the files that SharePoint
or OneDrive keep on your disk are such a folder). Nothing is fetched from a network. Each message becomes a record in
**Communications** with its day and time in UTC, who wrote to whom, the subject, the files
attached and the first 240 characters of the text (lines quoted from an earlier message are
left out). A message belongs to a record only where it names its identity, such as `q-0018`:
nothing is guessed. **Communication timeline** tells it all in the order it happened, marks
the messages that answer one another as one conversation (by the headers the mail programs
write, not by the subject) and shows what each record was told of. The same mail twice does not make two of each. The records
stay in your own journal; mail contains personal data of other people, so keep that journal
out of any shared or public place.

## Documents: Office, LibreOffice and PDF

*Import a document* and *Import a folder of documents* (Container menu; `import-documents
<file | folder>` from the command line; the import part of a page in the browser takes one
file) read `.docx`, `.xlsx`, `.pptx`, `.odt`, `.ods`, `.odp`, `.pdf` and plain text, their
macro and template kinds, and the old `.doc`, `.xls` and `.ppt`. No office
program is needed and nothing leaves your computer. Each document becomes an entry on the
**Communication timeline** with the day it was last changed, its author, the records it names
and the start of its text. A folder is read with everything under it, so the folder a
SharePoint library or OneDrive keeps on your disk can be brought in again later: only what
changed is new.

The lists (customers, daily meetings, quality events, tolerances, orders, requirements) can be
imported from `.xlsx`, `.xls` and `.ods`, from a table in `.docx`, `.doc`, `.odt` or `.pdf`, or
from CSV as before: the first sheet or table that has the named columns is taken. A PDF says
only where each piece of text stands, so its tables are read off the positions: check what was
taken in, above all when cells are empty or run over several lines.

Of an old presentation (`.ppt`) the text of the slides is read in their order; a table on a
slide comes as lines of text. What is not read, and is said so: scanned pages (there is no OCR)
and protected files.

## Messages saved from Outlook (`.msg`)

Drag messages from Outlook into a folder (or *Save as*) and give that folder to *Import a folder
of e-mail*, or enter it under **Folder** in the Connections window with *The folder holds
e-mail* ticked. This needs no password and no registration, so it also works where Microsoft
365 refuses other programs.

In the HTML view the e-mail and document import take several files at once: open the folder in
the file picker and press *Ctrl+A* (at most 32 MB together).

## Connections: content that comes in by itself

*Connections (mail, SharePoint, folders)* in the Container menu (in the browser: the button
under the Container part of a page) opens a window where you enter the access data. *Fetch now*
looks at once; *Fetch every N minutes* looks while the program runs. What is found is taken in
like an import and appears on the **Communication timeline**.

- **Shared folder.** The simplest way, with no password: the folder that SharePoint or OneDrive
  keeps in step on your disk, or a network folder. Only new and changed files are taken in.
- **Mailbox (IMAP).** Server (for example `imap.example.com`), user name, password or app
  password. Both what you received and what you sent are read (the server has to mark its
  sent folder, as most do), so the timeline shows question and answer. The first look goes back
  30 days, or as many as you type; typing a larger number later reads again without doubling
  anything. Your unread messages stay unread. With Gmail and most providers use an *app
  password* made in the security settings of the account, not your usual password.
- **Microsoft 365 and SharePoint.** Whoever looks after your Microsoft 365 registers an
  application once (Microsoft Entra ID, *App registrations*: public client, *Allow public client
  flows* on, delegated rights `Mail.Read` and `Sites.Read.All`) and gives you the *Directory
  (tenant) ID* and the *Application (client) ID*. Press *Sign in...*, type the code on the page
  that opens, sign in there, then press *I have signed in*. Your password is never typed into
  Open-EQMS. Many Microsoft 365 mailboxes do not accept a password over IMAP: use this.

Passwords and sign-ins are kept on your computer only, protected by your Windows account, in
`open-eqms-desktop.connections`, never in the container. *Forget passwords* removes them.
Nothing on the other side is changed or removed.

## 4. The full view

Switch with **Full view**. On the left is the menu of pages (Operations, Quality, Engineering, Risks,
Analytics and more), in the middle the page, on the right the selected record with its relations and
the actions that apply to it. Pages show key figures, charts, tables and findings; click a table row to
inspect it, a coloured cell or link to go to the page that explains it. The timeline at the bottom is the
history of every change; tick **Past state** and move the slider to see an earlier point.

**Something entered wrongly?** On the page of a register (suppliers, prospects, budgets,
projects and the others), and on the pages of claims, production orders, meeting items,
customers and their orders, deliveries, inventory (lots and issues from them), test results, calibration,
management review, waste, shift reports, maintenance, activities and the stops of a machine (pick the machine in *Operations*), pick the row and press *Correct record*: the form is filled with what
is recorded; change it and save. An emptied field takes its value away. Nothing is lost: the
history keeps what the record said before (from the command line: `set-record <id>
--field=value`). A failure of the failure catalog is corrected the same way, with *Correct pattern*;
the FMEA lines already taken from it keep their own words. The rules of the entry hold for
the correction: a closed claim, a finished order and finished maintenance stay as they are, a quantity stays above
what is already made, issued or delivered, and the name and code of a customer are not changed.
A measurement is judged again by its corrected value and limits; what is left of a lot moves
with the quantity received and with a corrected issue; on a delivered order the pieces of its
deliveries stay. The reason of an issue that passed an older or expired lot can be written anew,
not taken away. The pieces reported done on an open order are corrected by reporting them again.

## 5. Settings: how friendly

| Level | What you get |
|---|---|
| 1 Micromanagement | Everything shown and typed: command line, timeline, every page and every field. |
| 2 Detailed | The full view with the command line and pictures in the menu. |
| 3 Balanced | The full view without the command line; all with the mouse. |
| 4 Friendly (start) | The easy view; every field of every form is asked. |
| 5 Very friendly | The easy view; a form asks only what must be answered and takes the defaults for the rest. |

The level is kept for the next start.

## 6. Containers

**Container, Save container as...** writes a copy of everything recorded so far to a file.
**Open container...** replaces what you see with another copy. Open nothing you do not trust.

## 7. Command line

`open-eqms-demo` (source build only; not in the release zip) runs the same demo without a window:
`cargo run -p open-eqms-demo -- help` lists the commands. In the full view at levels 1 and 2 the same
commands can be typed in the **Command** line.

## 8. Limits of this alpha

- English only; the demo has sample data and sample content, not a real quality system.
- No sign-in, users or permissions yet.
- Not used with data you cannot lose; copy the journal file before trying anything.

## 9. Help, problems, feedback

Source, issues and licence: <https://github.com/dromation/open-eqms> (GPL-2.0-only).
