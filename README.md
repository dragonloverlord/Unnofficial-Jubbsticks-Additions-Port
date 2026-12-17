# **The Unofficial Jubbsticks Additions Port**
An unofficial community preservation port of Jubbsticks Additions for Animal Crossing: New Horizons (ACNH), created to keep this wonderful mod playable on modern updates

---
## **[Latest Mod Download](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/releases/latest)** | **[Optional Patches](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/releases/tag/UJAP-Optional-Patches)** | **[Report an Issue](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/issues/new/choose)**  
### ⚠️ **UNOFFICIAL BETA RELEASE**  

This is a work-in-progress testing build, not an official release from Jubbsticks. It is based on collaborative work from August 2026 before IRL responsibilities pulled Jubbsticks away from the project. While it has been tested and is largely playable, expect rough edges. Back up your save data before installing.


---
# **Important Rules & Expectations**

### **Please read these before downloading, reporting issues, or contributing**:
* **Do not contact Jubbsticks for support**: They are not maintaining this build and will not support saves used with it if they return for an official update. Direct all feedback to this repository. Additionally, If at any point Jubbsticks does return and a decision regarding an official release is made then I'll definitely post an update here saying as much as well explaining what it means for this repo / version.
* **Do not redistribute as official or re-upload**: Keep this clearly labeled as an Unofficial Beta. Do not upload it to GameBanana, Nexus Mods, or other modding sites without explicit permission from Jubbsticks. As doing so could cause unnecessary confusion for users and would likely lead to a bunch of fragmented half functional unsupported versions floating around the internet. 
* **No AI-generated spam**: Please do not submit AI-generated bug reports, code pull requests, or automated patches. As a solo maintainer with limited free time I can't review or merge AI-generated submissions. Additionally, even if I did have the free time to vet AI submissions I'd Still need Jubbsticks approval regarding the usage of AI in the development of the mod before I'd consider allowing it. 
* **Offline play only**: Playing modded ACNH online violates Nintendo's terms, risks account/console bans, and is completely untested in this beta. That said emulators with LDN functionality may work, but bug are to be expected. Additionally, the configuration of said emulator is the users responsibility and compatibility can't be guaranteed.
* **Zero tolerance for piracy**: Only legitimate, user-dumped copies of the game are supported. Pirated ROMs, repacks, and bad dumps can cause crashes and contain bugs that simply don't exist in a proper dump / copy of the game. No game files, keys, or firmware are hosted here, and any discussion or requests involving piracy will be removed immediately to protect the project from DMCA takedowns.
* **Be respectful**: Keep discussions family-friendly and treat everyone with basic decency.

---
# **Installing**
There are two supported ways of installing the mod and which one you use will likely come down to your setup.  

### **Regardless of Install Method, Device, or Emulator Make Sure To Have Made A Save And Have Completed The Tutorial BEFORE Installing The Mod or The Game Will Crash on Island Creation!**

### Atmosphere (Nintendo Switch & Accepted By Most Emulators)
* Download "Atmosphere" version from **[Releases](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/releases/latest)**.
* Extract the atmosphere folder onto the root of your SD card overwriting as needed.
* If any files conflict with other mods please consult the "Merging & File Info" section below.

### Emulator Mod Manager (Preferred By Some Emulators)
* Download "Emulator" version from **[Releases](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/releases/latest)**.
* Extract "Unofficial Jubbsticks Additions Port" folder to your emulators mods folder.
* Enable the mod in your emulators settings / mod settings.
* If any files conflict with other mods please consult the "Merging & File Info" section below.

### Patches
* **[Available Here](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/releases/tag/UJAP-Optional-Patches)**
* Simply extract over your installation of the mod allowing overwriting.
* In the case of Emulators / Mod Managers setting the patch to load after or replace the mods files (win conflict) should work in place of actually overwriting the mods files. Please be aware that the success of installing via this method is ultimately dependent on the emulator / mod manager and can fail in some cases. If in doubt simply overwrite the mods files with those of the patch.
* For additional details & differences between available patches as well as more in-depth and/or advanced details concerning the patches please consult the **[Available Patches Info ReadMe File](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/blob/main/patches/README.md)**.

### Mod Compatibility
* **[Shops Always Open Mod](https://gamebanana.com/mods/724342) (V0.1.2 or higher)**: The mod is now natively compatible as long as you allow UJAP to win all conflicts / replace that mods `SNPC_slo_02_Commune.bfevfl` and `SNPC_fox_11_Commune_Lorrery.bfevfl` files with those of UJAP. In other words **install the Shops Always Open Mod first then overwrite it with UJAP**.

### Merging & File Info
* If you have conflicting files (from other mods) while merging, I would suggest reviewing the list of **[common-conflicts](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/blob/main/FileInfo.md)** to understand what each of these files does. These tend to be important for the mod's functionality, but if you prefer the function provided by another mod you may pick and choose which files to include.
* Make sure to back up of your saves and make a backup of any mod you plan to before you delete / overwrite anything
* If using an emulator then you may have to adjust the load order of your mods or manually remove any conflicting files from the mod you want to be overwritten.
* **IMPORTANT** RSTB Patch Info (ResourceSizeTable.srsizetable): The mod comes with an RSTB file (in the System folder) that is required to load it's model / texture changes. If you want to use any mod that adds or changes textures / models then you'll have to generate a new ResourceSizeTable.srsizetable to avoid crashing. This can be done with Heavens Tool amongst other tools.

---
# **Known / Unfixable Issues**
* Flower plant icons replaced by new icons: This is essential until a means of adding new icons is available (likely via an ExeFS based approach or the like). As currently only replacement is possible.
* Crashing / failing to load texture / models if used with other texture replacement mods. ACNH requires a ResourceSizeTable.srsizetable that accounts for these sorts of changes and therefor you'll have to build your own with HeavensTool or the like otherwise ACNH will allocate memory wrong and crash / have loading issues.
* Crashing during the tutorial / initial island creation stage. This issue is common amongst many mods that make large numbers of changes to ACNH. The advised method of handling this issue is to simply disable / remove any installed mods until after you've completed the games tutorial and successfully saved your game.

---
# **Significant Differences & Feature Changes**
Obviously some stuff had to change to get things working again. Thankfully though it's required much less in terms of breaking changes than expected. So I'll simply keep a list of the confirmed / expected differences from the original here for now.

### Added
* **Stackable Items**: Fish, Insects, and Dive fish all stack now as do other things when possible like garbage (boots, tires, etc.) & clams.
* **Buy Everything From Shopping Catalog**: Technically this is a feature I added for debugging (there are a lot of items added and testing them is difficult since save editors don't have their IDs, variants, etc.). That said without using a save edited to have everything marked as found. This functionally makes it so you can order anything you've previously found (made, purchased, etc.) before and with the vanilla limit of 5 items a day and gem tools run 72000 bells a tool (14400 for a gem) it feels fair enough. If at a latter date when I can confidently release a stable update I'll consider removing / adding a version without this if desire is there for it. **Important** Please don't buy quest items or things you obviously should from the catalog like bridge building kits, wisp soul pieces, etc.
* **More Usable Items In The Paradise Planning DLC**: I enabled more item types for usage in the Paradise Planning DLC / Photo Studio as honestly the whole point of them is customization and design so it kind of only made sense to do so. Besides some of the mods items use odd types behind the scene so they'd be unavailable for use is vacation homes and such otherwise. That said none of the new stuff breaks anything, and it still follows the normal find it first to use it rule as in vanilla.

### Changed
* **Bait Bulk Crafting**: Technically ACNH now supports bulk crafting natively, but I did attempt to port the changes over anyway.
* **Bait Bulk Crafting Nook Miles Achievement**: Due to bulk crafting being a standard feature now there's a good chance this Nook Miles Achievement will simply be removed as it's borderline irrelevant / serves no purpose anymore.
* **Hotel DIY Deliveries**: Mod Added Tool & Balloon DIY recipes have been manually flagged as being invalid for the new Hotel DIY Deliveries feature so they don't show up as requests since they use the rare and hard to get gemstones from the mod and if enabled show up way too often as a request and do so at to high a quantity to be reasonably completed.
* **Tool Durability**: All tools are unbreakable now. In the future I may consider making a version with only the gold & gem tools unbreakable but for debugging / development simply making them unbreakable was the easiest option for the time being.
* **Stack limits**: Item stack limits have been increased to 254 AKA the hard limit (It's a 1 byte field and 255 / 0xFF is reserved so using it causes stacks to vanish or return to 1 randomly).

### Removed
* ~~**2 Bananas per Tree**: Relied on an external third-party ExeFS patch that is no longer available.~~ **Restored**: Use either the ExeFS \ Skyline patch **[Available Here](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/releases/tag/UJAP-Optional-Patches)** or the Atmosphere Cheat Code **[Available Here](https://github.com/dragonloverlord/Unnofficial-Jubbsticks-Additions-Port/blob/main/patches/README.md)**
* **Non-English Translations**: Removed for now because I only speak English and manually porting localization files is too time-consuming (one of the most tedious parts of porting this mod actually). Community translation contributions are always welcome though.

---
