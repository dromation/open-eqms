# Open-EQMS 0.2.1-alpha: user guide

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
made). The same from the command line: `make-documents [<document-id>] --for=<recipient> [--folder=<folder>]`;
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

**Medical device file.** `make-medical-file --for=<recipient> [--folder=..]`, or *Make medical device file* on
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
(or `make-ppap <submission-or-part-id> --for=<recipient> [--folder=<folder>]`). For each of the 18 elements the
level asks what is to be submitted, retained or defined by the customer. A file given for an
element (*Set element*, `--file=`), ours or a foreign one such as a supplier's, is copied
into `Provided`; otherwise the document is made from the records, as a text with a PDF, in
`Submit_to_customer` or `Retained`; the Part Submission Warrant is made from the submission
itself. `PPAP_Index.csv` says for each element where its document comes from or what is still
to bring, and `PPAP_<submission>_Binder.pdf` holds what is to be submitted in one PDF.

**For a supplier.** A supplier who makes a part and submits it by PPAP is handed the documents
it needs, and asked for the 18 PPAP elements back. Enter the part and its submission on the
PPAP page, click the submission in *Packages for suppliers* and press **Make supplier
package** (or `make-supplier-package <submission-or-part-id> --for=partner [--folder=<folder>]`). The folder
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
- Delete the journal to start from nothing.
- Beside the journal the program keeps `open-eqms-demo.db`: every event and transaction as it
  happened, with the time of your computer (UTC). Nothing in it is changed or removed. **Copy
  both files** to take your records along, or use *Container, Save container as*, which copies
  both.
- When the records are opened, what the journal gives is compared with what the database kept.
  If they differ (the journal was edited, or a newer program counts something else), the
  program says so and shows the kept records. A database that belongs to another journal is set
  aside as `<name>.set-aside-1.db`. A missing database is made again from the journal.
- What was entered before this had the times of a built-in demo clock; those stay.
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
| **Search**, **Past state** (full view) | Find a record by its identity or by words written in it (every word must be there, in any case); look at how things were at an earlier point in the history. |

**Dashboard** (in the menu under Workplace) shows the figures of the command center with three
charts - records open and finished, FMEA lines by risk level, indicators by state - and buttons
that record a claim, nonconformity, CAPA, audit or project. It only counts what the other pages
show.

The view in the browser has, besides the same pages and buttons:

- a row of tabs to the screens used most (Command center, Dashboard, KPIs, Due, Risk matrix,
  Process flow, SPC, Claims, Documents);
- menus that fold out of the top: **New** (record something from anywhere), **Container**
  (management report and slides as PDF, the container and the journal to download, Connections)
  and **Theme** (Light, Dark, or as the computer is set). The choice of theme is kept until the
  program is closed;
- on a wide screen the picked record beside the page.

The window itself follows the colours of the system.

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
in the browser it is downloaded. In the shell: `report record <id> --for=owner` and `report batch "LOT 7" --for=owner`;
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
`report management --notes="..." --file=report.pdf --for=owner` (the notes come on the cover) and
`report slides --file=slides.pdf --for=owner`.

**Sales**: *Prospects* are the companies that may become customers (source, next step, next
contact); *Make a customer* turns one into a customer with its code. *Sales overview* counts
prospects, open and won leads, the share won and the open quotations.

Not every talk needs every section. *Report: choose the sections...* (Container menu; in the
browser *Report or slides: choose the sections* under Reports) lets you tick what goes in. From
the command line: `report management --sections=claims,finance --for=owner`.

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

## Project folder: where everything is saved

At the start press *Project folder* on the Home page, then *New project folder* and choose the
folder of the project (*Choose...* in the window, the full path typed in the browser). Everything
that is made as a file goes into it: the project documents, the PPAP and supplier files, the
medical device file, the reports you name, and the files of the programs, each kind in its own subfolder. The newest record is the folder in use; an older one stays as the history of where the
project was kept. `--folder=<folder>` on a command still names another folder for that command.

## Software programs: the drawing or the spreadsheet beside the documentation

Open the page *Software*. Press *Use the programs found* to take in the programs that are
installed on this computer: the CAD programs (FreeCAD, SOLIDWORKS, Inventor, AutoCAD, Fusion,
Solid Edge, NX, Creo, CATIA, DraftSight, BricsCAD, LibreCAD), the spreadsheets LibreOffice Calc and
Excel, GNU Octave and KiCad. For any other press *New software program*, choose its kind, press
*Choose...* and pick the file that starts it (in the browser type its full path). A default file
can be entered in the record to be opened with the program.

Press *Open &lt;program&gt;*. The program starts in the subfolder of its kind in the project folder
(`CAD`, `Spreadsheets`, `Calculations`, `Electronics` or `Programs`), so what you save there lands
in the project; the newest files of that subfolder have a button. On Windows the window of the
program is placed on the right of the screen and the window of Open-EQMS on the left (*docking*),
so the documentation and the program are open together. Set *Place beside this window* to *no* in
the record to leave the windows where they are. On Linux and macOS the system places the windows.
Open-EQMS only starts the program: it is not built into this window, and it does not read its
files. `software-open <record> [<file>]` does the same from the command line.

You choose the programs. An AI connected to Open-EQMS can start one of them but cannot add or
change one. The paths are those of this computer: on another computer the page says which program
is not where its record says.

## Control charts: which one, and when the figures are preliminary

The SPC page draws the values one by one (I-MR), as means and ranges of subgroups of 3, 4 or 5
(Xbar-R), as means and standard deviations of larger subgroups of 8 or 10 (Xbar-S), or as counts
of defects on a c chart (only whole values that are not negative). *Subgroups by batch* takes the
values recorded one after another on the same batch or part (*Record value*, `--sample=`) as one
subgroup and names each point by it: ranges up to 10 values, standard deviations up to 25. It
charts the batches of the most common size and says which are left out. No capability index is read
from counts. A figure resting on fewer than 25 subgroups (or 100 single values) is said to be
preliminary, and a chart of counts says when the mean count is below 5 and its limits are rough.

For the *p* chart (share of defective units), the *np* chart (their number, samples of one size)
and the *u* chart (defects per unit), record the count and fill in *Out of* with the size of the
sample (`record-value <assignment> 3 --of=100`). Values without a size are left out and counted in a
note. When the samples differ in size, each point is judged with the limits of its own size and the
lines drawn are those of the average size.

## Fishbone and SIPOC

Two methods are drawn as well as listed, in the window, in the browser and in a PDF report; the shell
prints them as lines.

- **Ishikawa / 6M** draws the fishbone of the picked 8D: the problem at the head, the six categories on
  the bones, and on each bone what was entered with *Add entry*. A long cause is cut short in the picture;
  the table beside it, and the tip in the browser, have all of it.
- **SIPOC, BPMN & Turtle diagrams** draws a process map of the kind *sipoc*: suppliers, inputs, process,
  outputs and customers. Write several items in one field with commas or semicolons between them. Turtle
  and BPMN maps are kept as entries and are not drawn.

## Lessons learned: have we seen this before

Open the page *Lessons learned* (Quality). It puts each claim together with what was learned from
it: the problem, the causes, the actions, the 8D and the closing words come from the claim itself.
Press *New lesson* and give the claim id to add what the claim does not hold: the escape point
(why it was not detected), containment, the other lines and products checked, the documents
updated, the check that it worked and where the lesson applies. Set its status as the work goes on
(*draft*, *actions in progress*, *verified*, *closed*); an *obsolete* lesson no longer counts.
*Seen before* lists the defects that came more than once, with what was learned each time. The
page also names the closed claims that have no lesson and the lessons that do not say everything.

An AI connected to Open-EQMS can add a lesson only as a suggestion, marked as such; a person
approves, changes and closes lessons.

## Know-how: what we know, who can apply it, and did it work

Open the page *Know-how* (Quality). Press *New know-how record* and write the problem, cause,
action, evidence, where it applies and who is responsible; name the lesson or claim it came from
and the skill it takes (as named in the skills matrix). Move its status along as it is proven, from
*observation* to *reusable*; a replaced one is *superseded*. On *Reuse of know-how* record each
time it was used again and whether it worked.

The page counts, by rules written on it: what is proven (verified action and evidence), how many
people can apply each (level 3 or 4 in the skills matrix), what would leave with one person, what
was used again and whether it worked, and whether the same defect was claimed again after the
date it was confirmed. There is no score. An AI can add know-how only as a marked suggestion.

## Before the claim: what happened, lane by lane

Open the page *Before the claim* (also a button on *Customer Claims*) and pick the claim. It gathers
what the records tie to it by work order, line, product and machine: earlier claims of the same
defect, production orders and shifts, scrap and stops, material lots, maintenance, tooling and
changes, and values measured on a sample named as the work order. It shows the 90 days before the
claim was received, in lanes; pick a lane to see it alone and an event to see why it is there.

For this to work, give the claim its work order, line or product, and give the production orders,
material issues, stops and measurements theirs. Something that happened before a claim is a thing
to check, not proof that it caused it.

## Timeline across areas

*Timeline across areas* (Investigation) shows what happened to one product, line, work order or
machine: claims, orders and shifts, stops and scrap, material, maintenance, tooling, changes and
measured values, newest first, with a bar for each month. Pick the thing in the first table, a
lane to see it alone, an event to see what else happened that day. Each event says why it is
there. The names have to be written the same way in the records, apart from capital letters.
Events that are tied to the same thing did not for that reason cause each other.

## Problem solving: method, causes and evidence

Open *Problem solving* and press *New problem*: choose the method (8D, PDCA, DMAIC, A3, 5 Why,
Ishikawa, Is / Is not, 5W2H, CAPA, incident, supplier corrective action, maintenance), and write
what is seen, where and on which day. The page lists the steps of the method; fill them with *New
step entry*, naming the step as the table names it. Add the possible causes with *New possible
cause*.

Under *Possibly related* stand records with the same words as the problem and what happened before
it. **None of them is evidence until you accept it:** pick one and press *Accept as evidence*, then
complete the command, for example
`accept-evidence <problem> <record> --bearing=supports --hypothesis=<cause>`. Set a cause to
*confirmed* when evidence supports it, mark the reviews of FMEA, control plan and instructions, and
close. An AI can write steps and causes only as marked suggestions and cannot accept evidence.

**Closing the loop.** *What the FMEA already knows* lists the failure modes that read like the
problem, with their causes, ratings and controls. Pick a line and press *Link to the FMEA*. Fill in
*Action effective* and the day it was checked (*Correct record*). The table *Closed loop* then shows
the ten stages, from the real problem to watching that it does not return; a problem, claim or
nonconformity recorded after the check that reads the same or names the same failure mode is shown
as *came back*.

## Resilience: where one absence stops the work

The page *Resilience* lists, what stands alone first: skills that nobody or only one person can do
alone, know-how only one can apply, materials with one supplier, products planned on one machine,
and what shows in the practice (roles without a deputy, deviations and nonconformities that came
again, training and handover still open). It reads the skills matrix, know-how, purchase orders,
production orders and roles; it counts records and rates nobody.

## A copy of everything in a database

`export-database <file.db>` (command box or shell) writes all objects, events and transactions
into a new SQLite file, reads it back and compares. Any SQLite tool can open it. A file that
is there already is left alone. It is a copy: the program goes on working from its journal, and
what you change afterwards is not in the file.

## Business case

*Project documents* makes a **Business case** (`make-documents business_case --for=owner`): the strategic,
economic, commercial, financial and management case, each from the records (projects, SWOT,
concept reviews, prospects, quotations, contracts, suppliers, cost models with break-even,
budgets, investments, plan, team, risks). Nothing is typed into it: correct the record and make
it again. A part with no record says so. Cost and break-even figures are estimates.

## Documents for a supplier or a customer

Three documents are made to be sent out. Open-EQMS writes the file and its PDF in the folder
`Outgoing` of the project documents and sends nothing: read it, then send it yourself.

| Button | Where | What is in it |
|---|---|---|
| **Request for quotation** | *Suppliers* | the materials that stand on this supplier in *Supply network & sourcing*; with a part picked, the requirements, drawings and bill of materials linked to that part; the terms to be stated |
| **Questionnaire** | *Suppliers* | questions on the company, quality, capacity, measurement, delivery, safety and information, with places for the answers |
| **Make quotation** | *RFQ, feasibility & quotations* | product, quantity, price and total of the record, terms to fill in, a place to accept |

Click the record first: the button is for the one shown. The same as a command:

```
make-outgoing rfq <supplier-id> --for=partner [--part=<part>] [--quantity=N] [--by=YYYY-MM-DD]
make-outgoing questionnaire <supplier-id> --for=partner [--by=YYYY-MM-DD]
make-outgoing quotation <quotation-id> --for=partner [--valid-until=YYYY-MM-DD] [--currency=..]
```

What stays inside: the rating and delivery quality of a supplier and the cost of a product are
never written. A part goes into a request only when records are linked to it (`link-part`), so
that nothing of another part goes with it. A quotation needs a quantity and a price, and none
is made of a request assessed as not feasible. The forms are FRM-EX-01 to 03, with the same
document control block as the other official forms (`register-forms`).

## Stage gates and product lifecycle

*Stage gates* (Development & Design): press **New gate review** and give the product, the gate,
the decision and the cost model it was taken on. The break-even of that day is kept with the
record. The page shows it beside what the model says now, and names gates passed without an
estimate, passed although it did not pay off, or whose estimate has moved since. A kept figure is
not corrected: record a new gate review.

*Product lifecycle* (Sales): one record for each product, with a status from introduction to
withdrawn, the last day an order is taken, the day service ends and the costs over its life. Name
the product as orders, service cases and claims name it; the page counts what is still open for it
and lists products that have no lifecycle record. The cost over the life is the sum of the
estimates entered, not a costing to a standard.

## Classification of documents

Each controlled document (page *Documents*) has a **Classification**: not classified, public,
external, NDA protected, internal, confidential, trade secret, restricted IP or personal data.
The control block of every made document prints it. A request for quotation, questionnaire or
quotation is not made while its form is classified internal, confidential, trade secret,
restricted IP or personal data. A released document is reclassified by revising it. This is the
classification of a form; who may be sent a record is said below.

## Who may be sent what

*Information classification* (Compliance) says how a record is classified: public, external,
NDA-protected, internal, confidential, trade secret, restricted IP or personal data. Add an
entry with the id of the record; the latest entry holds and the earlier ones stay. It is not
corrected, only added to, and an AI cannot add one.

Every report, document set, package, container and HTML export asks who it is for:

| Recipient | Gets records classified |
|---|---|
| `owner` | every level |
| `inside` | public, external, NDA-protected, internal, confidential |
| `partner` | public, external, NDA-protected |
| `outside` | public, external |

A record that is **not classified counts as internal**, so it is in nothing made for a partner or
an outside party. Figures, charts and history are worked out from the records the recipient
gets, the pages say at their foot how many records were left out, and files for a narrower
recipient go into their own folder (`for_partner`, ...). On the command line add
`--for=<recipient>`, for example `export-html all.html --for=outside`.

What this does not do:

- It controls what the program makes, not who can read the journal or database file on disk.
  `export-database` and *Save container (journal)* are copies of those and hold everything.
- A classification belongs to one record. Records that belong to it (the steps of a claim, say)
  need their own.
- Text typed into a record that may be sent is sent as typed, also where it repeats something
  classified.
- What is shown on your own screen or printed by your own command is not filtered.

**A connected AI** (*AI leads*) gets what `inside` gets: no trade secret, restricted IP or
personal data, in its brief or in what its commands answer. It cannot name such a record,
export the database or make a file for `owner`. It can still record new things, and lines of an
answer that name a hidden record are left out. This holds for the address the program gives to
an AI. An AI that can read files on this computer can read the journal itself.

## What a made document holds

A table of a register page shows the first fields of a record. A made document holds the others
too: under the table, *the rest of each record* lists every other filled field, and a spreadsheet
(`.csv`) has them as further columns. The PDF report of a register page and the one HTML file of
the whole application hold them the same way. Read a document before it leaves the company: it now says
everything that was written on the records it takes. The request for quotation, questionnaire and
quotation take only the columns of the tables, as before.

## Measurement uncertainty

*Measurement uncertainty* (Quality): one record for each source of uncertainty of a measurement,
for example the certificate of the gauge (with its k), repeatability (standard deviation and the
readings averaged), the resolution step, or limits such as temperature. The page makes each a
standard uncertainty, combines those of the same measurement as independent (GUM), gives U with
k = 2, the share of each, and what is left of the tolerance for accepting a part (ISO 14253-1
default rule). Give every component of one measurement in the same unit.

Repeatability and reproducibility need not be typed: leave the value empty and choose a study of
the *MSA Gage R&R* page (on the command line `--study=<id>`). A Gage R&R gives both; a type 1 study gives repeatability
only. The budget follows the study.

## Validation of an analytical method and of cleaning

Both are under *Validations & Tests*.

*Analytical method validation*: enter a method with what it has to meet (least r², recovery
limits, largest RSD), then each value measured on *Method validation results*, naming the method
by its name or id. The page works out linearity with LOD (3.3 s / slope) and LOQ (10 s / slope),
accuracy as recovery, repeatability and intermediate precision as RSD, and says *met*, *not
met*, *no criterion* or *too few values* (linearity from 5 concentrations; accuracy from 9
determinations over 3 levels; repeatability so, or 6 at one level). Specificity and robustness
are not worked out.

*Cleaning validation*: enter each change from one product to the next on the same equipment, and
each swab on *Cleaning swabs*. The carryover allowed is worked out from the permitted daily
exposure, from a thousandth of the smallest dose, and as 10 ppm of the batch; **the lowest of
those is the limit**, and its share per swab is compared with what was found, corrected for the
swab recovery. The permitted daily exposure comes from a toxicological assessment; the program
does not work it out. Check the formulas and your criteria against your own procedure before you
rely on them.

## Qualification of equipment and processes (DQ, IQ, OQ, PQ)

**Qualification & validation planning** holds one record for each stage done:

```text
add-record qualification "Press 4" --kind=equipment --stage=iq --date=2026-02-10 --outcome=passed
```

The table **Where each subject stands** reads them by the name of the equipment or process:
of each stage the latest record holds, and the state says what failed, what is still to do, or
that a stage is older than the one it builds on. Records of people and suppliers, and cancelled
ones, are not read this way.

**Since it last passed** names corrective maintenance of the machine of that name, a failed
calibration of that name and an implemented engineering change that names it (its *Part*),
dated after the latest stage that passed. These are reasons to look, not a verdict: whether to
qualify again is for a person to decide. Records without a date are not counted, and a subject
is found only when its name is written the same way (capitals aside).

## Validation of computerized systems

**Validations & Tests > System validation** holds each digital system that touches a regulated
process (ERP, a spreadsheet, data capture, infrastructure, a cloud service, Open-EQMS itself)
and **System assurance records** what was tested, checked, approved or changed on it.

```text
add-record computerized-system "ERP" --risk=high --version=12.1 --electronic_records=yes
add-record system-assurance "Order booking test" --system=<id> --activity=scripted_testing --date=2026-05-02 --outcome=passed --version=12.1 --evidence=TR-14
```

What a system is asked for depends on its rated impact on product quality and safety:

| Impact | Asked for |
|---|---|
| low | requirements, risk assessment, testing (scripted, unscripted or a supplier assessment) |
| medium | requirements, risk assessment, testing (scripted or unscripted) |
| high | requirements, risk assessment, scripted testing, release approval |

With electronic records also a check of audit trail and access and a restore test; with
electronic signatures a signature check. Of each activity the latest record holds, and a test
of another version than the one in use does not count. A `change` record, or an implemented
engineering change that names the system, dated after the last test shows as **changed since
tested**.

This table is the program's own reading of a risk-based approach (GAMP 5, FDA Computer Software
Assurance), not the text of a regulation. **Evidence complete** means the records are there; it
is not a statement that the system is validated.

## Process validation

**Validations & Tests > Process validation** follows a process through the three stages: what is
critical in it (design), the qualification batches, and what its recorded values say in routine
production (continued verification).

```text
add-record validated-process Quenching --product=Cover
add-record process-parameter "Water temperature" --process=<id> --kind=process_parameter --characteristic="Water temperature"
add-record process-parameter Hardness --process=<id> --kind=quality_attribute --characteristic="Part hardness"
add-record qualification-batch B1 --process=<id> --date=2026-03-01 --outcome=passed
```

- **Design** needs at least one critical quality attribute and one process parameter.
- **Qualification** counts the batches passed one after another up to the latest decided one:
  three, unless the process says otherwise. Three is a custom, not a figure of a regulation.
- **Verification** reads by itself every value recorded for the named characteristic (the same
  values the SPC pages chart): values outside the requirement, chart signals, and Cpk against
  at least 1.33 unless the process says otherwise. As on the SPC pages, an index from fewer
  than 100 values is not yet a verdict.

**Verified** means these three show nothing to look at; whether the process is validated is for
your quality function to decide. The **stage** of a process (the status button) is what a person
sets; a process set to verification before the earlier stages are complete is listed.

## Transport and cold chain

*Supply Chain > Transport*. A shipment can name its packaging and route; a reading on
*Transport conditions & cold chain* gives the value measured, the lowest and highest allowed,
and if wanted the hours since loading. The table **Each shipment** on that page shows the number
of readings and how many are outside, the lowest and highest value, and the state:

- **within limits**: no reading is outside;
- **excursion: decide**: a reading is outside and nobody has decided about the goods;
- **excursion, released / rejected / returned**: the latest record on *Excursion assessments*.

On *Transport validation* enter packaging qualifications, temperature mappings and route risk
validations, each with its date, outcome, the hours it holds for and the next date. A
shipment's packaging and route are looked up there by name, and the column **Packaging and
route** says when one is not validated, failed, out of date, or was on the way longer than it
is validated for. Temperature mappings are recorded and not checked against shipments.

The program does not work out how long a value stayed outside and does not decide whether the
goods may be used.

## OEE (overall equipment effectiveness)

**Production > OEE** counts availability, performance and quality of each machine, day by day,
from what the shop floor reports anyway. Enter once for each machine:

```text
add-record oee-standard "Press 4" --shift_minutes=480 --break_minutes=30 --cycle_seconds=1
```

A row with `--product=<product>` gives that product its own ideal cycle time. Then report as
usual: each shift with all pieces made (scrapped ones included), scrap **with its date**, and
the stops with their date.

```text
report-shift <order> --date=2026-12-01 --shift=1 --outcome=realised --quantity=19271
report-scrap <order> 423 --reason=process --date=2026-12-01
report-downtime <machine> 30 --reason=planned_stop --date=2026-12-01
```

- **Planned time** is the shifts reported on the machine that day, each the shift length less
  the breaks, less the planned stops. Preventive maintenance is reported as a planned stop.
- **Availability** is planned time less the other stops, of the planned time. **Performance** is
  the pieces made at the ideal cycle time, of the running time. **Quality** is the pieces not
  scrapped, of the pieces made. **OEE** is the three multiplied.

A day that lacks a figure (no shift length, no cycle time, no pieces in a report) is shown with
the reason and is not added into the machine's totals. Stops or scrap without a date, and days
with stops but no shift report, are listed under **Not counted**. A performance above 100 % is
not cut: it says the cycle time or the count is wrong.

## Acceptance sampling

*Acceptance sampling* (Quality): a plan is the pieces taken and the most that may be defective.
With the good and poor share of defective the page says how often each is accepted, the worst
average outgoing quality, the smallest plan that accepts good 95 times and poor at most 10 times
in 100, and draws the curve. The figures are counted from the formulas; they are not the tables
or switching rules of ISO 2859 or ANSI/ASQ Z1.4.

A receiving inspection can be checked by a plan: choose it in the form (or
`--plan=<id> --defective=N`). The plan says how many pieces are checked (the whole delivery when
it is smaller than the sample) and, with the result left at *by the plan*, the delivery is
accepted or rejected by the number of defective pieces. A delivery the plan does not accept can
still be *accepted with deviation*, with the findings written; it cannot be recorded as accepted.

## Methods of development, production and market entry

- **Kano analysis** (Development & Design): one record for each respondent's two answers about a
  feature, how they take it when the product has it and when it lacks it. The page gives the
  category of each feature (must-be, one-dimensional, attractive, indifferent, reverse,
  questionable) with the better and worse shares.
- **Concept selection (Pugh)**: one record for each concept and criterion, better, the same or
  worse than the datum, with the weight of the criterion. The page counts and weighs, ranks the
  concepts of each decision and says which are not scored on every criterion.
- **Make or buy** (Supply Chain): cost per piece and fixed cost of both ways. The page gives the
  number of pieces where they cost the same and the two totals at the pieces expected. Cost only.
- **Line balancing** (Production): one record for each work element with its line, station and
  seconds, the takt time on one of them. The page gives the slowest station, the balance, the
  fewest stations the takt allows and the stations over it.
- **Markets & what applies there** (Compliance): a market is a target, operating or withdrawn.
  On a compliance requirement say which market and product it applies to; the market page lists
  what is not yet shown to be met. What applies is what you enter: the program assumes nothing
  about the law of any market.
- **Reliability of the machines** (*Maintenance* page): from the breakdowns reported as downtime,
  the mean minutes a machine stood and the mean calendar days between them.
- **Voice of the customer**: a need in the customer's words with its importance (1 to 5), the
  requirement it becomes and how it is measured. The page lists needs not yet turned into either.
- **Value analysis**: for each function of a product its importance and cost; the value index is
  the share of importance over the share of cost, below 1 for a function that costs more than it
  matters.
- **Design verification plan (DVP&R)**: requirement, test, acceptance criterion, samples, due
  date and status; failed tests and results without a report are listed, and a test past its date
  appears on *Due and overdue*.
- **Standard material profiles** and **Profile parts & cutting**: enter the profiles you can buy
  (stock length, mass, price, source) and the parts cut from them. The page gives length, mass,
  stock lengths to buy, offcut and cost. The cutting layout is good, not proven best.
- **Kanban & CONWIP** (Production): cards from demand, replenishment days, container and safety
  share; pieces under way by Little's law.
- **Equipment criticality** (Maintenance): class A, B or C by the rule shown on the page, and the
  class A equipment with no failure analysed.
- **Reliability-centred maintenance**: answer the questions about a failure mode; the page
  proposes a condition-based, scheduled or failure-finding task, redesign, or running to failure.
  It is a simplified decision order, not a check against SAE JA1011.
- **Work instruction guides** (Workplace): the steps of the work instruction of each function
  (engineering for automotive and medical devices, work at a station, business by stage gates
  or sprints, sales, development, marketing), the evidence each expects and when it is done.
  Enter one record for each attempt at a step. A step is done only when its latest attempt
  passed and names its evidence; failed attempts stay as the record of the loop.
- **Value of knowledge** (*Know-how* page): who can apply each know-how, the uses that worked,
  whether the problem came back, the hours it would take to work it out again, savings (counted
  only for a use that worked and names its evidence) and what is marked to be protected. These
  are indicators from records, not an accounting valuation.

## Due and overdue

Page *Due and overdue* (under Home) lists open records that are past their date, and those due
within 30 days, with who is responsible: actions, claim steps, production and sales orders,
maintenance, calibration, the management review, validation tests and the registers with a
*Due*, *Next* or *Review by* date. A record leaves the list when its status says it is
finished, or, for a check that comes round again, when a newer one is entered. The day is your
computer's (UTC); `page duedates 2026-12-31` shows how things will stand on another day. A
printed report names its day.

## Break-even

On *Product & process costing* a cost model takes the costs of one piece, the price, the fixed
costs and tooling, the pieces planned, and the basis (which prices and rates, as of when). The
table *Break-even* shows the margin per piece, how many pieces bring the fixed costs back and
what is left at the planned number. Figures not entered are named; it is an estimate, not a
measured cost.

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
