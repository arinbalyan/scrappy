# Central query intent live validation 2026-11-30

Opt-in full-registry live run with the central search intent and local tech
classification. Counts and domains only; no addresses, descriptions, or
credential values are retained.

## Run

- Generated at: 2026-11-30T10:54:20Z
- Report version: 3
- Search terms: `software engineer`, `fullstack developer`, `backend engineer`, `platform engineer`, `AI engineer`, `ML engineer`, `developer`
- Command: `SCRAPPY_LIVE_SEARCH='software engineer, fullstack developer, backend engineer, platform engineer, AI engineer, ML engineer, developer' SCRAPPY_LIVE_REPORT=/tmp/scrappy-live-query-intent-email.json cargo test --test live_harvest -- --ignored --nocapture`
- Raw report: `documentation/audits/central-query-intent-live-2026-11-30.json`

## Totals

- Sources: 107
- Emitted per source: 1,913
- Merged emitted: 1,913
- Raw records: 7,013
- Requests: 125
- Retries: 0
- Skipped: 76
- Bytes: 45,202,827
- Elapsed ms: 256,795
- Email mentions: 158
- Jobs with emails: 137
- Email domains: 93

## Classification and outcome counts

| Classification | Sources |
| --- | ---: |
| challenge_only | 7 |
| credential_only | 18 |
| environment | 22 |
| public_working | 45 |
| unredeemable | 1 |
| unresolved | 14 |

| Outcome | Sources |
| --- | ---: |
| challenge | 7 |
| failure | 22 |
| keyed | 18 |
| working | 60 |

## Per-source results

`Emitted`, `Raw`, `Skipped`, `Req`, `Ms`, `Mentions`, `Jobs+Mail`, and `Domains` are counts. `Class` is the allowlisted audit class.

| Source | Family | Class | Emitted | Raw | Skipped | Req | Ms | Mentions | Jobs+Mail | Domains |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| devopsjobs | FeedsApi | public_working | 746 | 1000 | 0 | 1 | 1209 | 116 | 101 | 75 |
| greenhouse | Ats | public_working | 243 | 243 | 0 | 1 | 1130 | 0 | 0 | 0 |
| arbeitnow | FeedsApi | public_working | 207 | 900 | 0 | 3 | 4480 | 0 | 0 | 0 |
| ats-gem | Ats | public_working | 100 | 300 | 0 | 1 | 4295 | 0 | 0 | 0 |
| internshala | HtmlStatic | public_working | 92 | 331 | 1 | 8 | 42790 | 0 | 0 | 0 |
| ats-workday | Ats | public_working | 62 | 200 | 0 | 10 | 19712 | 0 | 0 | 0 |
| realworkfromanywhere | FeedsApi | public_working | 54 | 118 | 0 | 1 | 2159 | 10 | 10 | 2 |
| ats-ashby | Ats | public_working | 39 | 173 | 0 | 1 | 421 | 0 | 0 | 0 |
| cryptojobslist | FeedsApi | public_working | 39 | 100 | 0 | 1 | 412 | 0 | 0 | 0 |
| weworkremotely | FeedsApi | public_working | 33 | 100 | 0 | 1 | 7578 | 11 | 6 | 5 |
| landingjobs | FeedsApi | public_working | 30 | 50 | 0 | 1 | 1378 | 0 | 0 | 0 |
| remoteok | FeedsApi | public_working | 26 | 100 | 0 | 1 | 4185 | 6 | 6 | 4 |
| himalayas | FeedsApi | public_working | 24 | 200 | 1 | 10 | 31255 | 0 | 0 | 0 |
| workingnomads | FeedsApi | public_working | 22 | 36 | 0 | 1 | 2720 | 0 | 0 | 0 |
| ats-workable | Ats | public_working | 15 | 1000 | 62 | 1 | 1024 | 0 | 0 | 0 |
| builtin | HtmlStatic | public_working | 15 | 25 | 0 | 1 | 624 | 0 | 0 | 0 |
| getonboard | FeedsApi | public_working | 15 | 20 | 0 | 1 | 1325 | 0 | 0 | 0 |
| jobicy | FeedsApi | public_working | 14 | 50 | 0 | 1 | 1238 | 0 | 0 | 0 |
| golangjobs | FeedsApi | public_working | 13 | 15 | 0 | 1 | 1042 | 0 | 0 | 0 |
| pythonjobs | FeedsApi | public_working | 12 | 20 | 0 | 1 | 93 | 1 | 1 | 1 |
| jobvite | Ats | public_working | 10 | 49 | 1 | 1 | 4896 | 7 | 7 | 1 |
| railsjobs | FeedsApi | public_working | 10 | 11 | 0 | 1 | 1419 | 0 | 0 | 0 |
| wellfound | HtmlStatic | public_working | 10 | 48 | 0 | 1 | 573 | 0 | 0 | 0 |
| ats-trakstar | Ats | public_working | 9 | 29 | 0 | 1 | 3975 | 0 | 0 | 0 |
| cryptocurrencyjobs | FeedsApi | public_working | 8 | 47 | 0 | 1 | 541 | 0 | 0 | 0 |
| huggingfacejobs | HtmlStatic | public_working | 8 | 9 | 0 | 1 | 451 | 0 | 0 | 0 |
| jobspresso | FeedsApi | public_working | 6 | 20 | 0 | 1 | 185 | 0 | 0 | 0 |
| fossjobs | FeedsApi | public_working | 5 | 10 | 0 | 1 | 1640 | 2 | 2 | 2 |
| remotive | FeedsApi | public_working | 5 | 15 | 0 | 1 | 180 | 1 | 1 | 1 |
| aijobs | HtmlStatic | public_working | 5 | 22 | 0 | 1 | 1759 | 0 | 0 | 0 |
| reed | HtmlStatic | public_working | 5 | 25 | 0 | 1 | 1363 | 0 | 0 | 0 |
| wordpressjobs | FeedsApi | public_working | 5 | 10 | 0 | 1 | 1098 | 0 | 0 | 0 |
| hnalgolia | FeedsApi | public_working | 4 | 50 | 0 | 1 | 667 | 2 | 2 | 2 |
| berlinstartupjobs | FeedsApi | public_working | 4 | 12 | 0 | 1 | 545 | 0 | 0 | 0 |
| 4dayweek | FeedsApi | public_working | 3 | 25 | 0 | 1 | 745 | 2 | 1 | 1 |
| jobsch | FeedsApi | public_working | 3 | 20 | 0 | 1 | 1033 | 0 | 0 | 0 |
| ats-recruitee | Ats | public_working | 2 | 19 | 0 | 1 | 2274 | 0 | 0 | 0 |
| hackernews | FeedsApi | public_working | 2 | 27 | 0 | 32 | 77033 | 0 | 0 | 0 |
| hasjob | FeedsApi | public_working | 2 | 19 | 0 | 1 | 1323 | 0 | 0 | 0 |
| ats-oracle | Ats | public_working | 1 | 100 | 0 | 1 | 1752 | 0 | 0 | 0 |
| ats-pinpoint | Ats | public_working | 1 | 5 | 0 | 1 | 1397 | 0 | 0 | 0 |
| ats-smartrecruiters | Ats | public_working | 1 | 33 | 0 | 1 | 620 | 0 | 0 | 0 |
| ats-teamtailor | Ats | public_working | 1 | 15 | 0 | 1 | 1047 | 0 | 0 | 0 |
| jobdataapi | FeedsApi | public_working | 1 | 20 | 0 | 1 | 1353 | 0 | 0 | 0 |
| ukvisajobs | FeedsApi | public_working | 1 | 3 | 0 | 1 | 114 | 0 | 0 | 0 |
| academiccareers | FeedsApi | unresolved | 0 | 50 | 0 | 1 | 1822 | 0 | 0 | 0 |
| adp | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| adzuna | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ats-phenom | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ats-recruiterflow | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ats-rippling | HtmlStatic | unredeemable | 0 | 20 | 0 | 1 | 957 | 0 | 0 | 0 |
| ats-successfactors | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ats-talentlyft | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ats-ukg | Ats | unresolved | 0 | 0 | 0 | 1 | 957 | 0 | 0 | 0 |
| authenticjobs | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| bamboohr | Ats | unresolved | 0 | 140 | 0 | 1 | 2139 | 0 | 0 | 0 |
| breezyhr | Ats | unresolved | 0 | 757 | 0 | 1 | 448 | 0 | 0 | 0 |
| canadajobbank | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| careerjet | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| careeronestop | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| comeet | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| conservationjobs | FeedsApi | unresolved | 0 | 207 | 0 | 1 | 721 | 0 | 0 | 0 |
| coroflot | FeedsApi | unresolved | 0 | 30 | 0 | 1 | 702 | 0 | 0 | 0 |
| crelate | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| crunchboard | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| deel | FeedsApi | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| dice | FeedsApi | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| djinni | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| echojobs | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ecojobs | FeedsApi | unresolved | 0 | 50 | 0 | 1 | 5328 | 0 | 0 | 0 |
| findwork | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fountain | FeedsApi | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| freelancercom | FeedsApi | unresolved | 0 | 25 | 11 | 1 | 631 | 0 | 0 | 0 |
| freshteam | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| functionalworks | HtmlStatic | challenge_only | 0 | 0 | 0 | 1 | 280 | 0 | 0 | 0 |
| gunio | HtmlStatic | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| headhunter | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| higheredjobs | FeedsApi | unresolved | 0 | 16 | 0 | 1 | 1216 | 0 | 0 | 0 |
| hiringcafe | HtmlStatic | challenge_only | 0 | 0 | 0 | 1 | 303 | 0 | 0 | 0 |
| hiringthing | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| icims | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| icrunchdata | FeedsApi | challenge_only | 0 | 0 | 0 | 1 | 818 | 0 | 0 | 0 |
| infojobs | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ismartrecruit | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| jazzhr | Ats | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| jobindex | HtmlStatic | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| jobscore | Ats | unresolved | 0 | 24 | 0 | 1 | 210 | 0 | 0 | 0 |
| jobsdb | FeedsApi | unresolved | 0 | 15 | 0 | 1 | 704 | 0 | 0 | 0 |
| jobsinjapan | FeedsApi | unresolved | 0 | 20 | 0 | 1 | 612 | 0 | 0 | 0 |
| jobstreet | FeedsApi | unresolved | 0 | 15 | 0 | 1 | 601 | 0 | 0 | 0 |
| jobtechdev | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| jobylon | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| joinrise | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| loxo | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| manatal | Ats | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mycareersfuture | FeedsApi | unresolved | 0 | 20 | 0 | 1 | 697 | 0 | 0 | 0 |
| nofluffjobs | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| remotefirstjobs | FeedsApi | challenge_only | 0 | 0 | 0 | 1 | 226 | 0 | 0 | 0 |
| simplyhired | HtmlStatic | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| snagajob | FeedsApi | challenge_only | 0 | 0 | 0 | 1 | 129 | 0 | 0 | 0 |
| startupjobs | FeedsApi | challenge_only | 0 | 0 | 0 | 1 | 126 | 0 | 0 | 0 |
| talroo | FeedsApi | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| themuse | FeedsApi | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| usajobs | Keyed | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| web3career | FeedsApi | credential_only | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| wuzzuf | HtmlStatic | challenge_only | 0 | 0 | 0 | 1 | 115 | 0 | 0 | 0 |
| ycjobs | Keyed | environment | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

## Timing

- Working samples: 45
- Median: 1,323 ms
- p95: 31,255 ms
- Max: 77,033 ms

| Fastest | ms | Slowest | ms |
| --- | ---: | --- | ---: |
| pythonjobs | 93 | hackernews | 77033 |
| ukvisajobs | 114 | internshala | 42790 |
| remotive | 180 | himalayas | 31255 |
| jobspresso | 185 | ats-workday | 19712 |
| cryptojobslist | 412 | weworkremotely | 7578 |
| ats-ashby | 421 | jobvite | 4896 |
| huggingfacejobs | 451 | arbeitnow | 4480 |
| cryptocurrencyjobs | 541 | ats-gem | 4295 |
| berlinstartupjobs | 545 | remoteok | 4185 |
| wellfound | 573 | ats-trakstar | 3975 |

## Top aggregate domains

| Domain | Jobs mentioning |
| --- | ---: |
| livekit.io | 11 |
| cgi.com | 8 |
| egnyte.com | 7 |
| kinaxis.com | 4 |
| docusign.com | 3 |
| innovasolutions.com | 3 |
| paloaltonetworks.com | 3 |
| stefanini.com | 3 |
| yelp.com | 3 |
| coder.com | 2 |
| fiserv.com | 2 |
| mavenclinic.com | 2 |
| minerva.io | 2 |
| rabobank.nl | 2 |
| scires.com | 2 |
| signalfire.com | 2 |
| spglobal.com | 2 |
| sus.org | 2 |
| thomsonreuters.com | 2 |
| activisionblizzard.com | 1 |

## Comparison with earlier unfiltered health sweep

| Metric | Earlier sweep | Central query intent |
| --- | ---: | ---: |
| Sources | 107 | 107 |
| Working outcomes | 60 | 60 |
| Working with emitted jobs | 54 | 45 |
| Raw records | 7,235 | 7,013 |
| Emitted jobs | 6,308 | 1,913 |
| Requests | 127 | 125 |
| Skipped | 927 | 76 |
| Email mentions | 307 | 158 |
| Jobs with emails | 259 | 137 |
| Unique email domains | 170 | 93 |
| Median latency | 1,220 ms | 1,323 ms |

Central terms reach sources that bind search slots, while local tech
classification removes catalog records outside the requested software
engineering intent. Raw intake stayed close to the earlier sweep.
The lower emitted count is the intended precision filter, not a fetch
failure. Fifteen sources reported a working request but emitted no
classified records for these search terms.
