# Yozakura na Windows 11

[English](../README.md) · [Français](FR.md)

Jeśli chcesz tylko obejrzeć program, pobierz **Yozakura-Demo.exe**. Strzałkami przejdziesz przez sześć przykładowych ekranów. Klawisz Esc zamyka podgląd. Demo nie zmienia pulpitu.

## Instalacja

![Okno instalatora](Setup-pl.png)

1. Otwórz **Yozakura-Setup.exe** i wybierz **Polski** w prawym górnym rogu.
2. Wybierz folder i zaznacz panele, które chcesz otwierać w Yozakurze. Jeśli wystarczy Ci zegar z muzyką, zostaw wszystkie cztery pola puste.
3. Zdecyduj, czy chcesz mieć skrót na pulpicie i uruchamiać aplikację po zalogowaniu. Obie opcje są domyślnie wyłączone.
4. Kliknij **Zainstaluj**. Skrót pojawi się w menu Start. Jeśli zostawisz zaznaczoną opcję uruchomienia po instalacji, od razu zobaczysz widżety.

**Yozakura.exe** to wersja przenośna. Po otwarciu wybierz język w lewym dolnym rogu ustawień i kliknij **Uruchom Yozakura**. Zamknij poprzednią edycję, zanim uruchomisz pulpit z drugiej.

Program wymaga Windows 11 x64 i .NET Framework 4.8. Pliki nie mają podpisu cyfrowego.

## Na co dzień

**Ctrl + Alt + Y** otwiera ustawienia. Miasto dla pogody i strefę drugiego zegara wybierasz oddzielnie. Oba pola na początku są puste. Jako tapetę możesz wskazać własny film. Jeśli przeniesiesz plik, wybierz go ponownie.

Kliknij prawym przyciskiem kwiatek obok zegara, żeby włączyć lub wyłączyć obsługę menu Windows. Jeśli w instalatorze nie zaznaczyłeś żadnego panelu, włączenie tej opcji uruchomi wszystkie cztery grupy. Tak samo działa wersja przenośna.

| Skrót | Co otwiera |
| --- | --- |
| Win lub Win + S | Start lub wyszukiwanie |
| Win + A lub Win + Ctrl + V | Szybkie ustawienia lub mikser |
| Win + V | Historię schowka |
| Win + N | Powiadomienia i kalendarz |

Kliknięcie daty zwija kalendarz. Krzyżyk na powiadomieniu usuwa je również z Windows. Przytrzymaj Shift i kliknij zegar na pasku, żeby skorzystać z oryginalnego panelu.

## Dane i odinstalowanie

Historia schowka wymaga włączenia w Windows i może zawierać prywatne teksty. Dostęp do powiadomień zależy od uprawnień systemowych. Wyszukiwane nazwy miast, a przy pobieraniu pogody współrzędne i strefa czasowa, trafiają do [Open-Meteo](https://open-meteo.com/).

Aplikacja zapisuje ustawienia, ścieżki filmów i dzienniki w `%LOCALAPPDATA%\YozakuraInstalled`. Wersja przenośna używa `%LOCALAPPDATA%\YozakuraPublic`. Nie wysyłaj tych folderów ze zgłoszeniem błędu.

Jeśli korzystasz z animowanego kursora lub pływającego paska zadań, wyłącz je przed usunięciem programu. Zamknij Yozakurę z menu przy zegarze. W ustawieniach Windows otwórz **Aplikacje → Zainstalowane aplikacje → Yozakura → Odinstaluj**. Wersję przenośną usuniesz, kasując plik EXE. Ustawienia zostają na komputerze.
