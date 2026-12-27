-- p2-leash: a leash in use is not dropped
--@include mgroom
--@include m8b
give("uncursed leash"); give("uncursed apple"); des.monster({ id = "pony", x = u.ux + 1, y = u.uy, peaceful = 1 });
