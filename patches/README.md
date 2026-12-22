# **Patches Info**
Information regarding available patches and what they change.

---

## **Patches**

### **Vanilla Durability**:
* Restores full vanilla game tool durability.
* Makes **ALL** tools breakable. This includes gemstone and silver tools due to them sharing a durability setting with vanilla gold tools.
* Can be used without UJAP as a tool durability override, although it's of limited use as vanilla durability is the default for ACNH with no mods installed.

### **Jubbsticks Durability**:
* Restores original Jubbsticks mods durability.
* Makes all tools **EXCLUDING** gold tools breakable. Due to gemstone and silver tools sharing a durability setting with vanilla gold tools. They will also be unbreakable as was the case in the original Jubbsticks mod.
* Can be used without UJAP to apply the original Jubbsticks mods durability settings to the vanilla game.

### **Classic Durability**:
* Everything's Unbreakable except axes excluding golden, silver, and gemstone axes.
* Made by request. It basically makes ACNH tools behave as they did in previous entries with breakage only present in non-final tier axes.
* Can be used without UJAP to apply the classic Animal Crossing games durability settings to the vanilla game.

### **Item Stack Standalone Mod**:
* Is already integrated into UJAP by default so if you're using UJAP then this patch is unnecessary.
* Is meant to be used on its own. So **Don't Use With UJAP**, or you'll crash.
* Allows Insects, Fish, Dive Fish, Manilla Clams, and Trash to stack to 254.
* Allows all stackable items to stack to 254.
* Uses and requires a ResourceSizeTable (\romfs\System\Resource\ResourceSizeTable.srsizetable) to avoid crashing.
* Requires a user made ResourceSizeTable if used with any mod(s) that also uses a ResourceSizeTable.
* Requires a user made ResourceSizeTable if used with any mod(s) that also add textures or models.
* You can make your ResourceSizeTable using either **[Heavens Tool](https://github.com/acnhmodding/HeavenTool)** (Requires existing modding knowledge) or via **[ACNH RSTB Fixer](https://catmona.github.io/acnh-rstb-fixer/)** (Simpler but may fail to work for more advanced mod lists requiring special tweaking, although you typically wouldn't merge such mods with other mods anyway).

### **2 Bananas Per Tree Patch**:
* Restores the 2 bananas per tree functionality present in the original mod.
* **Requires ACNH V3.0.3** as it's an ExeFS mod and as such can not be guaranteed to work on other ACNH V3.0.X releases outside ACNH V3.0.3 (Ex. 3.0.0, 3.0.1, 3.0.2).
* Uses Skyline to inject its changes (`exefs\subsdk9`).
* Is compatible with Quality of Life Enhancements.
* Uses Quality of Life Enhancements `exefs\main.npdm` file instead of the default Skyline one in order to increase compatibility.
* The Atmosphere cheat code below can be used in place of this patch should the use of an ExeFS mod be undesirable or impractical.
```
[2 Bananas Per Tree Patch ACNH 3.0.3]
04000000 0113B45C AA1303E0
04000000 0113B460 94550899
04000000 0113B464 B40000F4
04000000 0113B468 7123C01F
04000000 0113B46C 52813B48
04000000 0113B470 7A481004
04000000 0113B474 52800048
04000000 0113B478 1A880508
04000000 0113B47C B9000288
```
