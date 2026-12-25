# Test data

`catalog-excerpt.xml`: an unchanged excerpt (3 of 15 components: `fs-packages`, `fs-tasks`, `zentinel`) of `catalog.xml` of the repository
`FreeSynergy-Net/Catalog` at commit e64ce1be69bb8ef11ccb6ef47565242a39faabf4 (lines 1-70 and 732 to the end; the root element is the real one). It is the
real catalog format: `fs-serial`, `fs-expires`, `type="service"`, rpm/deb artifacts with `fs-format` and `fs-signature`, many `<custom>` values.

`flathub-3.xml`: three unchanged components (`ai.lmstudio.lm-studio`, `app.drey.Biblioteca`, `app.drey.Haystack`) picked from the Flathub
collection `https://dl.flathub.org/repo/appstream/x86_64/appstream.xml.gz` (downloaded 21.12.2026); the root element is written as in the source.
The three were chosen because they carry categories, keywords, content rating, launchables, bundles, screenshots with thumbnails, and branding.

`fedora-3.xml`: three unchanged components (`atomorun.desktop`, `bluefish.desktop`, `com.arminstraub.krop`) picked from `/usr/share/swcatalog/xml/fedora.xml.gz`
of a Fedora installation (package `appstream-data`, 21.12.2026); the older Fedora shapes are in it: `<pkgname>`, `<source_pkgname>`, `<kudos>`, `<mimetypes>`,
`<languages>`, `type="desktop"`. Both files are catalog metadata of other projects, used here only as reader test input.

Licence of the excerpts: the three components of each file carry a `<project_license>` of their own project but NO `<metadata_license>` element, and the catalogs state no licence for the metadata in the files themselves; so the licence of the metadata of the excerpts is NOT stated by the source in these files and is not claimed here (card in the CHECKLIST: read the licence statement of the Flathub and the Fedora catalog and name it here, or replace the excerpts by files we write ourselves, before the first release).
