# The Valheim mod ecosystem after 1.0, in numbers

Measured 2026-10-26 from the package index the Mod Manager keeps on disk (`cache/index/1793024814635.*`, fetched
2026-10-26 15:26 local time, Thunderstore `package-listing` blob and Hexium's listing). "Created" is the package's
first version, "updated" its latest version. The "AI Generated" category is self-declared by the author
(Thunderstore's global rules ask for it and treat untested or non-functional AI-generated mods as spam; nobody
verifies the tag), so every AI share below is a floor, not a measurement of AI use.

Background facts: Valheim 1.0 left early access on 2026-09-09 (PC, PS5, Switch 2, crossplay). The launch weekend
peaked above 308,000 concurrent players on Steam; the game had sold more than 10 million copies by April 2022.

## Size of the two stores

| store        | packages | modpacks | deprecated | NSFW | "AI Generated" | versions |
| ------------ | -------: | -------: | ---------: | ---: | -------------: | -------: |
| Thunderstore |   13,960 |    5,626 |      5,817 |   87 |          2,321 |  107,091 |
| Hexium       |    2,117 |      254 |         91 |    0 |              5 |   12,082 |
| merged index |   14,756 |          |            |      |                |          |

Thunderstore without modpacks: 8,334 mods, 2,643 of them deprecated, 2,253 tagged AI. Hexium opened in mid-2026
(every package was created in 2026, 473 in July alone, mostly mirrored).

The median latest version is 128 KB (Thunderstore) and 177 KB (Hexium). A static scan of every current
non-modpack mod on Thunderstore is a download in the low gigabytes, not a data-centre job.

## The wave since 1.0 (Thunderstore, mods without modpacks)

| period                  | mods created | per day |   AI-tagged | median downloads AI / not | deprecated already |
| ----------------------- | -----------: | ------: | ----------: | ------------------------: | -----------------: |
| before 2026             |        4,022 |         |     57 (1%) |             9,171 / 5,041 |              2,151 |
| 2026-01-01 … 2026-09-08 |        1,216 |     4.8 |   547 (44%) |                 937 / 715 |                260 |
| 2026-09-09 … 2026-10-26 |        3,096 |    65.9 | 1,649 (53%) |                 297 / 273 |                232 |

Packages created per month on Thunderstore, all categories: 2026-07 258, 2026-08 235, 2026-09 1,850, 2026-10 1,656
(26 days). The tag rises with the wave: 129 AI-tagged packages created in August, 806 in September, 914 in October.

Authors: 1,178 namespaces published a mod since 1.0; 1,018 of them (86%) had never published on Thunderstore
before, and they account for 2,435 of the 3,096 new mods. The ten most prolific publishers since 1.0 released
19 to 38 mods each; six of the ten tag all or nearly all of them AI. The median new mod has 2 versions.

Reception: the 3,096 mods created since 1.0 together hold 2.47% of all Thunderstore mod downloads. At the median
an AI-tagged new mod (297 downloads) and an untagged one (273) are received the same; 700 of the 3,096 have fewer
than 100 downloads. The tag does not sort the market, and the established mods are not displaced: the top 100
packages hold 59.5% of all downloads, the top 500 hold 85.3%, the median package has 672.

## The old half of the problem: liveness

Of the 1,871 non-deprecated mods created before 2026, 656 (35%) have a version since 1.0 and 646 (35%) have had
no version for more than two years. For two thirds of the established catalogue, "works on 1.0" is unknown from
the store's data alone. Community trackers after 1.0 list mods as "confirmed", "no reports yet" and "unverified",
and a preloader patcher (`Valheim10Compatibility`) exists to keep pre-1.0 mods loading.

## What the platforms do about AI content (October 2026)

| platform     | rule                                                                                                                                                                                                                                   |
| ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Thunderstore | "AI Generated" category where the community offers it; untested or non-functional AI mods count as spam; undisclosed significant AI use may lead to removal                                                                            |
| Nexus Mods   | tiered tags (AI-Generated Content, AI Media, AI Assisted); not banned; removal after a credible complaint from an affected creator; wrong tagging is moderated                                                                         |
| Modrinth     | since 2026-08-13 content that is entirely or primarily AI-generated is not allowed; partial use needs a "Contains AI-generated content" disclosure; grace period ended 2026-09-27                                                      |
| Steam        | disclosure field since 2024; 7,818 of ~114,000 games (7%) disclosed by July 2025, about one in five 2025 releases; a sample of the top 100 new releases found fewer than half of the AI-using titles disclosed                         |
| Obsidian     | "Obsidian Community" (2026-05-12): a scorecard per plugin with automated checks (code quality, security, malware); announced extensions: disclosures, privacy labels, artifact attestation, manual review results, capability adoption |

All of them classify by author behaviour (disclosure) rather than by the artifact. Only Thunderstore's "non-functional
= spam" and Obsidian's scorecard name verifiable properties.

## Precedents from other ecosystems

- **Stack Overflow** (Information Systems Research, 2023): ChatGPT cut questions by 14% on average and 28% by May
  2023 while the average quality of the remaining questions rose. Volume loss and quality gain came together.
- **curl** bug bounty: confirmed reports fell from about 15% of submissions to below 5% once AI-written reports
  arrived; the project closed HackerOne submissions on 2026-02-01 after 87 confirmed vulnerabilities in seven
  years. A gate that only filters by effort ends with the door closed.
- **npm provenance** (Sigstore, 2023 beta): 3,800 projects published build attestations, 134 of them high-impact.
  Declared, verifiable provenance adopted without a mandate, because the registry shows the badge.
- **F-Droid**: an inclusion policy (free software only, reproducible rebuilds, declared anti-features) enforced
  by rebuilding from source. Trusted, small, slow; it never replaced the Play Store and never tried.

## Reading

1. The volume shift is real and sudden: the submission rate rose 14-fold within a week of 1.0, and six of seven
   new mods come from authors with no history. The Mod Manager's own index grew past what the browse view was
   designed for.
2. The community's pain is a signal problem on two axes, not one: quality and maintenance of the new (median 2
   versions, 300 downloads), liveness of the old (two thirds unverified on 1.0). Download counts answer neither.
3. The AI tag does not help the consumer (same median reception) and cannot be verified. Rules that classify the
   author push towards non-disclosure (Steam's top-100 sample). Rules that classify the artifact (loads without
   errors on build X, declares what it patches, source linked, licence present) can be checked by a machine and
   hold for human and AI authors alike.
4. The data needed for artifact rules exists and is cheap: every version is a small zip with DLLs whose Harmony
   patch targets, assembly references and config keys are readable without running the game, and a dedicated
   server loads BepInEx plugins headless, so "does it load on the current build" is a scriptable test.

Sources: Thunderstore global rules (wiki.thunderstore.io/moderation/global-rules), Nexus Mods news 14850 and
Shacknews 150216, Modrinth "AI policy and disclosures" (2026-08-13), Totally Human Media Steam analysis as
reported by VGC and Insider Gaming (July 2025), TechRaptor top-100 sample, Obsidian blog "The future of plugins"
(2026-05-12), Information Systems Research "Can ChatGPT Kill User-Generated Q&A Platforms?", The Register and
The New Stack on curl (2025, 2026), Sigstore blog "npm provenance GA", F-Droid inclusion policy, TheSixthAxis
and mein-mmo.de on the 1.0 launch.
