# Rekkefølgen

Hvert oppdrag som endrer kode, går i denne rekkefølgen, uten unntak:

1. **Plan.** Arkitekt skriver planen, med lista «Ferdig når».
2. **Kode.** Koder følger planen.
3. **Sjekk.** Verifiserer kjører sjekken.
4. **Bygg.** Koder committer, og Verifiserer bygger og starter
   containeren.
5. **Kontroll.** Kontrollør prøver hvert punkt i «Ferdig når».

Er Prosjektet i drift, bytter 4 og 5 plass: kontrollen kommer før
byggingen.
