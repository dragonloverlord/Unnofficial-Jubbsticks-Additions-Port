# **Patches Info**
Information regarding available patches and what they change.

---

## **Patches**

### **Vanilla Durability**:
* Restores full vanilla game tool durability.
* Makes **ALL** tools breakable. This includes gemstone and silver tools due to them sharing a durability setting with vanilla gold tools.

### **Jubbsticks Durability**:
* Restores original Jubbsticks mods durability.
* Makes all tools **EXCLUDING** gold tools breakable. Due to gemstone and silver tools sharing a durability setting with vanilla gold tools. They will also be unbreakable as was the case in the original Jubbsticks mod.

### **Classic Durability**:
* Everything's Unbreakable except axes excluding golden, silver, and gemstone axes.
* Made by request. It basically makes ACNH tools behave as they did in previous entries with breakage only present in non-final tier axes.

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
