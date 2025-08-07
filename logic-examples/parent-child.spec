# % Prolog-Text mit Fakten
# mann(adam).
# mann(tobias).
# mann(frank).
# frau(eva).
# frau(daniela).
# frau(ulrike).
# vater(adam, tobias).
# vater(tobias, frank).
# vater(tobias, ulrike).
# mutter(eva, tobias).
# mutter(daniela, frank).
# mutter(daniela, ulrike).

# adam.mann
# tobias.mann
frank.mann
# eva.frau
# daniela.frau
ulrike.frau

tobias.vater = adam
frank.vater = tobias
ulrike.vater = tobias

tobias.mutter = eva
frank.mutter = daniela
ulrike.mutter = daniela

