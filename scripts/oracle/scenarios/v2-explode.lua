-- v2-explode: rndmonnam: an explosion of fire that hits several monsters and her
--@include mgroom
u.giveobj(obj.new("uncursed scroll of fire"));
des.monster({ id = "jackal", x = 11, y = 5, peaceful = 0, asleep = 0 });
des.monster({ id = "newt", x = 9, y = 5, peaceful = 0, asleep = 0 });
des.monster({ id = "lichen", x = 10, y = 4, peaceful = 0, asleep = 0 });
