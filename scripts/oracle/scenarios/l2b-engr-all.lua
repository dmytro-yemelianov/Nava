-- l2b-engr-all: the list of all seen or remembered engravings
--@include mgroom
--@include m8b
des.monster({ id = "newt", x = u.ux+2, y = u.uy+0, asleep = 1 });des.monster({ id = "gnome", x = u.ux+5, y = u.uy+3, peaceful = 1, asleep = 1 });des.monster({ id = "little dog", x = u.ux+1, y = u.uy+1, peaceful = 1, asleep = 1 });at("uncursed apple", 1); at("uncursed potion of healing", 4, 2); at("boulder", 6); des.trap({ type="arrow", x=u.ux+3, y=u.uy-2, seen=true }); des.trap({ type="bear", x=u.ux+7, y=u.uy+1, seen=true }); des.engraving({ coord = {u.ux+2, u.uy+2}, type="engrave", text="Elbereth" }); des.engraving({ coord = {u.ux+9, u.uy}, type="burn", text="a very long text which goes on" });
