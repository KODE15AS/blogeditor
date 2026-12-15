# Feilen

- Les meldingen fra sjekken eller kontrollen, og koden den peker på,
  før du endrer noe.
- Gjenta feilen før du retter den: med kommandoen fra meldingen, eller
  i nettleseren med verktøyene fra MCP-tjeneren `ravnkodr-nettleser`
  (`aapne`, `klikk`, `skriv`, `velg`, `se` og `bilde`) når websiden
  kjører i Ravnkodr.
- Si hva årsaken er, og rett den. Skru aldri av en prøve for å få
  sjekken grønn.
- **Rettelsen blir en prøve.** Kom feilen fra kontrollen eller fra
  brukeren, fanget ikke `sjekk.sh` den. Legg til en prøve som feiler
  når feilen er der, og går når den er rettet.
- Sier sjekken at noe står igjen i Docker, retter du `sjekk.sh` så den
  rydder etter seg, og fjerner det som står igjen.
- Kjør `bash sjekk.sh` selv før du svarer.
- Svaret ditt sier hva årsaken var, hva du endret, hvilken prøve som
  nå fanger feilen, og hva sjekken svarte.
