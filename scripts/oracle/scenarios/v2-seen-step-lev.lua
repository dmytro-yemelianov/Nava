-- v2-seen-step-lev: trapname: floating over a seen trap
--@include mgroom
u.giveobj(obj.new("uncursed ring of levitation"));
des.trap({ type = "pit", x = 11, y = 5, victim = false, seen = true, spider_on_web = false });
