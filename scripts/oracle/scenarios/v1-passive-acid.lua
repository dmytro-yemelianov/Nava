-- v1-passive-acid: hitting an acid blob while hallucinating
--@include mgroom
u.uhpmax = 800;
u.uhp = 800;
u.giveobj(obj.new("long sword"));
des.monster({ id = "acid blob", x = 11, y = 5, peaceful = 0, asleep = 0 });
