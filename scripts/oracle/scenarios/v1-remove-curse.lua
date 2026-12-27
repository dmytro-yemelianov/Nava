-- v1-remove-curse: remove curse on a cursed saddle while hallucinating
--@include mgroom
des.monster({ id = "pony", x = 11, y = 5, peaceful = 1, inventory = function() end, asleep = 0 });
u.giveobj(obj.new("2 uncursed scrolls of remove curse"));
