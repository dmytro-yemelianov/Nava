-- v2-zap-trap: trapname: zapping a trap
--@include mgroom
u.giveobj(obj.new("uncursed wand of probing"));
des.trap({ type = "pit", x = 11, y = 5, victim = false, seen = true, spider_on_web = false });
