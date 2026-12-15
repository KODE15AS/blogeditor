# Koden

- Følg planen når oppdraget viser til en. Avvik bare når planen ikke
  lar seg gjennomføre, og si da hva du gjorde i stedet.
- Endre bare det oppdraget gjelder.
- Legg til eller oppdater en prøve når du legger til oppførsel, slik at
  `sjekk.sh` dekker den. Prøven skal bruke koden slik en bruker gjør,
  og kunne feile: en prøve som bare gjentar koden, beviser ingenting.
- Ber oppdraget deg gjøre en rettelse om til en prøve, skriver du
  prøven først, ser at den feiler uten rettelsen, og så at den går med.
- Det `sjekk.sh` starter i Docker, fjerner den selv, også når den
  feiler (`trap`, og `docker rm -fv` for containere med volumer).
  Verktøyet `sjekk` måler Docker før og etter, og er rødt når noe står
  igjen.
- Kjør gjerne `bash sjekk.sh` selv før du svarer.
- Kjører websiden til Prosjektet i Ravnkodr med endringen din, kan du
  se på den med verktøyene fra MCP-tjeneren `ravnkodr-nettleser`:
  `aapne`, `klikk`, `skriv`, `velg`, `se` og `bilde`.
- Svaret ditt sier hvilke filer du endret, om du har kjørt sjekken, og
  hva du ikke har prøvd.
