# Yozakura pour Windows 11

[English](../README.md) · [Polski](PL.md)

Pour découvrir les menus, ouvrez **Yozakura-Demo.exe**. Les flèches permettent de parcourir six écrans d’exemple. Appuyez sur Échap pour quitter. La démo ne modifie pas le bureau.

## Installation

![Fenêtre d’installation](Setup-fr.png)

1. Ouvrez **Yozakura-Setup.exe** et choisissez **Français** en haut à droite.
2. Choisissez un dossier et les panneaux que vous voulez confier à Yozakura. Si vous voulez seulement l’horloge et les commandes de lecture, laissez les quatre cases décochées.
3. Vous pouvez ajouter un raccourci sur le bureau et lancer Yozakura à chaque connexion. Ces deux options sont désactivées par défaut.
4. Cliquez sur **Installer**. Un raccourci apparaît dans le menu Démarrer. Si vous gardez la dernière case cochée, les widgets apparaissent dès la fin de l’installation.

Pour utiliser la version portable, ouvrez **Yozakura.exe**, choisissez la langue en bas à gauche et cliquez sur **Lancer Yozakura**. Quittez la version en cours avant de lancer l’autre.

Les deux éditions nécessitent Windows 11 x64 et .NET Framework 4.8. Les exécutables ne sont pas signés.

## Utilisation

**Ctrl + Alt + Y** ouvre les paramètres. Choisissez séparément une ville pour la météo et une autre pour la seconde horloge. Les deux champs sont vides au départ. Si vous choisissez une vidéo comme fond d’écran, gardez le fichier à son emplacement.

Un clic droit sur la fleur près de l’horloge permet de suspendre ou de réactiver les raccourcis choisis. Si vous n’avez sélectionné aucun panneau, activer cette option donne accès aux quatre groupes. C’est aussi le fonctionnement de la version portable.

| Raccourci | Panneau |
| --- | --- |
| Win ou Win + S | Démarrer ou recherche |
| Win + A ou Win + Ctrl + V | Réglages rapides ou mélangeur |
| Win + V | Historique du presse-papiers |
| Win + N | Notifications et calendrier |

Cliquez sur la date pour replier le calendrier. La croix supprime aussi la notification dans Windows. Pour retrouver les actions de la notification d’origine, maintenez Maj et cliquez sur l’horloge de la barre des tâches.

## Données et désinstallation

L’historique du presse-papiers doit être activé dans Windows. Il peut conserver des textes privés. L’accès aux notifications dépend des autorisations Windows. [Open-Meteo](https://open-meteo.com/) reçoit le nom recherché puis les coordonnées et le fuseau horaire choisis pour la météo.

Les paramètres, les chemins des vidéos et les journaux restent dans `%LOCALAPPDATA%\YozakuraInstalled` ou, pour la version portable, dans `%LOCALAPPDATA%\YozakuraPublic`. Gardez ces dossiers privés.

Désactivez le curseur animé et la barre flottante si vous les utilisez. Quittez Yozakura depuis la zone de notification. Ouvrez **Paramètres Windows → Applications → Applications installées → Yozakura → Désinstaller**. Pour la version portable, supprimez simplement l’exécutable après avoir quitté le programme. Les paramètres restent sur le disque.
