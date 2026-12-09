# JOVIAN

App privée de prise de notes en Rust.

## Plan

### Intro

Jovian sera mon app de prise de notes personelle.
Language: Rust
Structure modulaire ou tout est un plugin.
Language du texte: Markdown

### MVP

Coeur de l'app (sans aucun plugin)
Une page vide, en haut a droite le bouton pour créer une nouvelle note et un peu a gauche celui pour ouvrir le menu dépliant des notes.
Encore un peu a gauche il y a le bouton pour afficher le markdown avec son format visuel (Titre écrit en grand etc.)

![Image1](Image1.png)

![Image2](Image2.png)

Faire command + s permet de sauvegarder le texte au format .md, le mettre dans un dossier local. Ensuite, ces mêmes fichiers peuvent êtres re-ouverts depuis le fameux menu dépliant en haut a droite.

Ceci est le MVP du project.

## Plugins

Le plus grand objectif de cette app soit que elle soit très modulable pour être la moin distrayante que possible. Le minimalisme extrème de l'app de base est voulu pour que l'on puisse la perfectionner en créant ses propres plugins et en les ajoutant ou enlevant a volonté. Etant donné que l'app est en Rust il faut trouver un moyen de rendre les plugins faciles a enlever et rajouter mais en gardant la compilation de l'app.

Les plugins peuvent être choisis dans un menu (par exemple sur sur -> Jovian -> paramètres -> plugins dans la bare des tâches. On peut coches les plugins, (détécte les plugins glissés dans un dossier plugin a coté du dossier des fichiers .md) et ensuite un petit bouton redemarrer pour activer ou desctiver les plugins selectionnés.)

Idées de plugins de base:

Plugin texte: Ajoute un petit bouton en haut pour personnaliser le texte. Il permet de mettre en italique, en gras, barré etc.

Plugin claude: ajoute un petit bouton qui ouvre un menu a coté avec claude code directement ouvert dans la page .md pour des modifications ia rapides.

Plugin themes: Ajoute des thèmes pour changer la couleur de l'app.

Plugin cloud: Permet de choisir si sauvegarder localement ou sur un cloud avec le command + s.

Plugin Share: ajoute un bouton partager qui permet d'envoyer la page par mail, discord, ou meme simplement exporter le fichier autre part.

#
