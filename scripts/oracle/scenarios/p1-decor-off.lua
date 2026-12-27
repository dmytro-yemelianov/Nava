-- p1-decor-off: without mention_decor nothing is told of the furniture walked over
--@include mgroom
--@include m8b
ter("{", 1); des.terrain(u.ux+2, u.uy, "K"); ter("\\", 3); des.altar({ x = u.ux+4, y = u.uy, align = "neutral" }); des.grave(u.ux+5, u.uy, "x"); des.door({ x = u.ux+7, y = u.uy, state = "open" }); des.door({ x = u.ux+9, y = u.uy, state = "nodoor" }); des.door({ x = u.ux+11, y = u.uy, state = "broken" }); des.stair({ dir = "down", x = u.ux+13, y = u.uy });
