-- v2-float-up: trapname: levitating out of a pit
--@include mgroom
u.giveobj(obj.new("uncursed ring of levitation"));
des.trap({ type = "pit", x = 11, y = 5, victim = false, seen = true, spider_on_web = false });
