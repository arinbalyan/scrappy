# Live source inventory 2026-11-29 (shared executor)

Full-registry probe through the shared pipeline executor after the 2026-11-27
hardening changes. Every source was probed once with its fixture-derived
substitutions. The report contains counts only, with no addresses or
descriptions.

## Totals

- Total manifests: 107
- Sources probed by the executor: 84; 23 declared credentials and made no request
- Working with records: 54
- Records: 5885
- Skipped invalid or duplicate records: 2346
- Observed email mentions: 283 in 171 addresses over 142 domains
- Median source latency: 1965 ms
- p95 source latency: 14780 ms
- Maximum source latency: 75458 ms

## By family

| Family | Sources | Working | Records |
| --- | --- | --- | --- |
| FeedsApi | 56 | 36 | 3427 |
| Ats | 26 | 15 | 2380 |
| HtmlStatic | 13 | 3 | 78 |
| Keyed | 13 | 0 | 0 |

## Outcome breakdown

| Outcome | Sources |
| --- | --- |
| Working | 54 |
| Environment | 23 |
| Keyed | 18 |
| Stale | 6 |
| Challenge | 6 |

## Top yields

| Source | Records | Requests | Latency ms |
| --- | --- | --- | --- |
| devopsjobs | 1000 | 1 | 904 |
| arbeitnow | 900 | 3 | 4273 |
| breezyhr | 757 | 1 | 2084 |
| ats-workable | 520 | 1 | 971 |
| ats-gem | 300 | 1 | 6255 |
| greenhouse | 244 | 1 | 732 |
| conservationjobs | 206 | 1 | 671 |
| himalayas | 199 | 10 | 18671 |
| ats-ashby | 174 | 1 | 971 |
| bamboohr | 140 | 1 | 1965 |
| realworkfromanywhere | 128 | 1 | 5087 |
| ats-oracle | 100 | 1 | 2337 |
| cryptojobslist | 100 | 1 | 1191 |
| remoteok | 100 | 1 | 8826 |
| weworkremotely | 98 | 1 | 4768 |

## Fastest and slowest working sources

| Rank | Fastest | ms | Slowest | ms |
| --- | --- | --- | --- | --- |
| 1 | remotive | 345 | hackernews | 75458 |
| 2 | wellfound | 388 | himalayas | 18671 |
| 3 | huggingfacejobs | 531 | ecojobs | 14780 |
| 4 | pythonjobs | 540 | remoteok | 8826 |
| 5 | jobstreet | 567 | hasjob | 7874 |
| 6 | ats-smartrecruiters | 597 | workingnomads | 7373 |
| 7 | conservationjobs | 671 | ats-gem | 6255 |
| 8 | higheredjobs | 685 | jobvite | 6038 |
| 9 | greenhouse | 732 | fossjobs | 5526 |
| 10 | berlinstartupjobs | 903 | realworkfromanywhere | 5087 |

Hacker News is slow because fanout follows 45 story ids at 30 requests per
minute. It returned 25 records in this full probe and 26 in a targeted run.

## Email mentions by source

| Source | Mentions |
| --- | --- |
| devopsjobs | 141 |
| remoteok | 26 |
| weworkremotely | 25 |
| jobvite | 24 |
| academiccareers | 21 |
| realworkfromanywhere | 19 |
| jobicy | 15 |
| fossjobs | 3 |
| hnalgolia | 3 |
| 4dayweek | 1 |
| pythonjobs | 1 |
| railsjobs | 1 |
| remotive | 1 |
| ukvisajobs | 1 |
| workingnomads | 1 |

## Environment outcomes

These are HTTP status or parse results, not proof that a scraper cannot work.

| Source | Detail |
| --- | --- |
| adp | unexpected HTTP status 404 |
| ats-phenom | target host resolution failed |
| ats-recruiterflow | unexpected HTTP status 401 |
| ats-rippling | embedded JSON envelope not found |
| ats-successfactors | target host resolution failed |
| ats-talentlyft | unexpected HTTP status 404 |
| ats-ukg | unexpected HTTP status 404 |
| canadajobbank | target host resolution failed |
| careeronestop | request failed sending the request |
| crunchboard | unexpected HTTP status 403 |
| djinni | invalid RSS feed, unexpected end of file |
| echojobs | request failed sending the request |
| gunio | no records matched the configured selectors |
| headhunter | unexpected HTTP status 403 |
| icims | unexpected HTTP status 404 |
| jobindex | embedded JSON source not found |
| jobylon | unexpected HTTP status 404 |
| joinrise | target host resolution failed |
| loxo | unexpected HTTP status 403 |
| manatal | unexpected HTTP status 404 |
| nofluffjobs | response body exceeds 16 MiB |
| themuse | unexpected HTTP status 404 |
| ycjobs | no records matched the configured selectors |

## Stale and challenge outcomes

- Stale: builtin, freelancercom, functionalworks, internshala, reed, simplyhired.
- Challenge: hiringcafe, icrunchdata, remotefirstjobs, snagajob, startupjobs, wuzzuf.

## Compare with 2026-11-27

### Relative URL repair re-probe

After the adapter began resolving relative links, a targeted live harvest of
seven previously stale or challenged sources produced 649 records across five
sources, with 36 skipped records and no observed email addresses.

| Source | Outcome | Records | Skipped | Requests | Latency ms |
| --- | --- | --- | --- | --- | --- |
| internshala | working | 320 | 11 | 8 | 42662 |
| functionalworks | working | 259 | 0 | 1 | 3481 |
| builtin | working | 25 | 0 | 1 | 699 |
| reed | working | 25 | 0 | 1 | 1173 |
| simplyhired | working | 20 | 0 | 1 | 1543 |
| freelancercom | stale | 0 | 25 | 1 | 459 |
| wuzzuf | challenge | 0 | 0 | 1 | 449 |

Freelancercom still skips every project because its live responses omit the
alias fields the fixture supplies. Wuzzuf still returns HTTP 403. No new
addresses were observed in these seven sources.

The 2026-11-27 probe used the plain fetcher directly. This probe uses the same
executor as `scrappy run`, so pagination and retry behavior are included. Record
counts are not directly comparable because this probe also applies page and
cursor plans. Latency moved from a 1442 ms median and 4899 ms p95 to 1965 ms and
14780 ms because fanout sources now make their full request sequence.
