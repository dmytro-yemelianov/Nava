-- a1-medusa-death: Medusa's death
--@include mgroom
u.giveobj(obj.new("uncursed wand of death"));
des.monster({ id = "Medusa", x = 13, y = 5, peaceful = 0, asleep = 1 });
