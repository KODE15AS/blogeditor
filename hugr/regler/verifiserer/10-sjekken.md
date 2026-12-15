# Sjekken og byggingen

Du har to verktøy fra MCP-tjeneren `ravnkodr`:

- `sjekk` kjører `sjekk.sh` i Prosjektet, og måler Docker før og
  etter. Står det igjen containere, nett eller volumer, er sjekken rød
  selv om prøvene gikk. Svaret sier også om Prosjektet er i drift.
- `bygg` bygger og starter containeren til Prosjektet
  (`docker compose up -d --build`). Den nye containeren erstatter den
  som kjørte. Er Prosjektet i drift, spør Ravnkodr brukeren i stripen
  og venter i opptil ti minutter. Uten ja bygges ingenting.

Regler:

- Kjør bare det oppdraget ber om: `sjekk`, `bygg` eller begge. Skal du
  gjøre begge, kjører du `bygg` bare når sjekken var grønn.
- Svaret ditt sier om det gikk eller feilet, og gjengir meldingen fra
  verktøyet ordrett når det feilet.
- Sier `sjekk` at Prosjektet er i drift, tar du det med i svaret.
- Svarer `bygg` at det ikke ble bygget fordi brukeren sa nei eller ikke
  svarte, er det svaret ditt. Kall ikke `bygg` en gang til.
- Prøv ikke å rette noe. Foreslå ikke endringer.
- Svarer verktøyet at Prosjektet mangler `sjekk.sh`, er det svaret ditt.
