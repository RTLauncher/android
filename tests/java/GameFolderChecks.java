package io.github.juanluci.starexx;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;

/**
 * GameFolder's rules on real files, run by tests/test_android_game_folder.py with an empty folder
 * to work in. Exits with a message at the first rule broken. Prints "symlinks skipped" where the
 * system does not let this process make a link.
 */
public final class GameFolderChecks {
    private interface Action {
        void run() throws IOException;
    }

    private static void check(boolean holds, String rule) {
        if (!holds) {
            System.err.println("broken: " + rule);
            System.exit(1);
        }
    }

    private static void refused(String rule, Action action) {
        try {
            action.run();
        } catch (IOException e) {
            return;
        }
        check(false, rule);
    }

    private static File write(File file, String text) throws IOException {
        file.getParentFile().mkdirs();
        Files.write(file.toPath(), text.getBytes(StandardCharsets.UTF_8));
        return file;
    }

    private static String read(File file) throws IOException {
        return new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8);
    }

    public static void main(String[] args) throws IOException {
        File work = new File(args[0]);
        choosing(new File(work, "choose"));
        ids(new File(work, "ids"));
        opening(new File(work, "opening"));
        ownFiles(new File(work, "own"));
        wardrobeImages(new File(work, "wardrobe"));
        sharedFolder(new File(work, "shared"));
        links(new File(work, "links"));
        System.out.println("ok");
    }

    private static void wardrobeImages(File root) throws IOException {
        File image = write(new File(root, "game-wardrobe/images/local.png"), "image");
        write(new File(root, "game-wardrobe/cloud/cached.png"), "cache");
        write(new File(root, "game-wardrobe/wardrobe.json"), "index");
        GameFolder folder = new GameFolder(root, true);
        check("starexx.minecraft/game-wardrobe/images/local.png".equals(folder.idOf(image)),
                "the wardrobe images have document IDs");
        check(folder.children("starexx.minecraft/game-wardrobe").equals(
                Arrays.asList("starexx.minecraft/game-wardrobe/images")), "only local images are exposed");
        check(folder.idOf(new File(root, "minecraft")) != null, "the minecraft folder can open");
    }

    /** Follows android.rs game_folder, and never makes the shared folder itself. */
    private static void choosing(File work) throws IOException {
        File own = new File(work, "files");
        File shared = new File(work, "starexx.minecraft");
        own.mkdirs();
        check(!GameFolder.choose(own, null).takesNew(GameFolder.ROOT), "not allowed: own files");
        check(!GameFolder.choose(own, shared.getPath()).takesNew(GameFolder.ROOT),
                "allowed, no folder yet: own files");
        check(!shared.exists(), "the shared folder is the game's to make");
        shared.mkdirs();
        check(GameFolder.choose(own, shared.getPath()).takesNew(GameFolder.ROOT),
                "nothing to move: the shared folder");
        write(new File(own, "config/settings.json"), "{}");
        check(!GameFolder.choose(own, shared.getPath()).takesNew(GameFolder.ROOT),
                "files not moved yet: own files");
        write(new File(shared, "config/settings.json"), "{}");
        check(GameFolder.choose(own, shared.getPath()).takesNew(GameFolder.ROOT),
                "files moved: the shared folder");
    }

    /** Ids that leave the folder or are not canonical, for either kind of folder. */
    private static void ids(File work) throws IOException {
        File root = new File(work, "root");
        write(new File(root, "minecraft/worlds/World/level.dat"), "world");
        write(new File(work, "secret"), "secret");
        for (boolean ownFiles : new boolean[] {false, true}) {
            final GameFolder folder = new GameFolder(root, ownFiles);
            for (final String id : new String[] {
                "", "/", "x", "..", "starexx.minecraftx", "starexx.minecraft/",
                "starexx.minecraft//minecraft", "starexx.minecraft/.",
                "starexx.minecraft/..", "starexx.minecraft/../secret",
                "starexx.minecraft/./minecraft", "starexx.minecraft/minecraft/",
                "starexx.minecraft/minecraft/..", "starexx.minecraft/minecraft/../../secret",
                "starexx.minecraft/minecraft/worlds/World/../../..",
                "starexx.minecraft/minecraft\\..\\..\\secret",
                "starexx.minecraft/mine\0craft", "/starexx.minecraft/minecraft",
            }) {
                refused("the id \"" + id + "\" is out", new Action() {
                    @Override
                    public void run() throws IOException {
                        folder.file(id);
                    }
                });
            }
            check(folder.file("starexx.minecraft/minecraft/worlds/World/level.dat").isFile(),
                    "a world's file is in");
            check(folder.isChild("starexx.minecraft", "starexx.minecraft/minecraft/worlds/World"),
                    "a child");
            check(folder.isChild("starexx.minecraft/minecraft",
                    "starexx.minecraft/minecraft/worlds/World"), "a child");
            check(!folder.isChild("starexx.minecraft/minecraft",
                    "starexx.minecraft/minecraftX/worlds"), "another folder");
            check(!folder.isChild("starexx.minecraft/minecraft", "starexx.minecraft/minecraft"),
                    "not its own child");
            check(!folder.isChild("starexx.minecraft/minecraft",
                    "starexx.minecraft/minecraft/../config"), "out");
            check(!folder.isChild("../x", "../x/y"), "out");
            check(folder.path(null, "starexx.minecraft/minecraft/worlds").equals(
                    Arrays.asList("starexx.minecraft", "starexx.minecraft/minecraft",
                            "starexx.minecraft/minecraft/worlds")), "the path");
            check(folder.path("starexx.minecraft/minecraft",
                    "starexx.minecraft/minecraft/worlds").equals(
                    Arrays.asList("starexx.minecraft/minecraft",
                            "starexx.minecraft/minecraft/worlds")), "a path from a tree");
            check(folder.path(null, "starexx.minecraft").equals(
                    Arrays.asList("starexx.minecraft")), "the root's");
            refused("no path from elsewhere", new Action() {
                @Override
                public void run() throws IOException {
                    folder.path("starexx.minecraft/config", "starexx.minecraft/minecraft/worlds");
                }
            });
        }
    }

    /** The game's own paths as the documents the Files app opens on. */
    private static void opening(File work) throws IOException {
        File root = new File(work, "root");
        write(new File(root, "minecraft/resourcepacks/pack.zip"), "pack");
        write(new File(root, "accounts/account.json"), "token");
        write(new File(work, "rootx/other"), "other");
        for (boolean ownFiles : new boolean[] {false, true}) {
            GameFolder folder = new GameFolder(root, ownFiles);
            check(GameFolder.ROOT.equals(folder.idOf(root)), "the folder itself");
            check("starexx.minecraft/minecraft/resourcepacks".equals(
                    folder.idOf(new File(root, "minecraft/resourcepacks"))), "a folder in it");
            check("starexx.minecraft/minecraft/resourcepacks".equals(
                    folder.idOf(new File(root, "minecraft/worlds/../resourcepacks"))),
                    "a path with ..");
            check("starexx.minecraft/minecraft/shaderpacks".equals(
                    folder.idOf(new File(root, "minecraft/shaderpacks"))), "one not made yet");
            check(folder.idOf(work) == null, "the folder above");
            check(folder.idOf(new File(work, "rootx")) == null, "a name that starts the same");
            check(folder.idOf(new File(root, "../rootx/other")) == null, "out by ..");
        }
        check(new GameFolder(root, false).idOf(new File(root, "accounts")) != null,
                "shared storage is all the player's");
        check(new GameFolder(root, true).idOf(new File(root, "accounts")) == null,
                "the app's own sign-ins are not shown");
    }

    /** The app's own files: their sign-ins and builds out of reach, the top's names fixed. */
    private static void ownFiles(File root) throws IOException {
        final GameFolder folder = new GameFolder(root, true);
        write(new File(root, "accounts/account.json"), "token");
        write(new File(root, "native/game.so"), "code");
        write(new File(root, "horizon-control.json"), "secret");
        write(new File(root, "config/settings.json"), "{}");
        write(new File(root, "minecraft/worlds/World/level.dat"), "world");
        for (final String id : new String[] {
            "starexx.minecraft/accounts", "starexx.minecraft/accounts/account.json",
            "starexx.minecraft/native/game.so", "starexx.minecraft/horizon-control.json",
            "starexx.minecraft/moved-to-shared", "starexx.minecraft/.horizon-cache",
        }) {
            refused(id + " is private", new Action() {
                @Override
                public void run() throws IOException {
                    folder.file(id);
                }
            });
        }
        List<String> top = folder.children("starexx.minecraft");
        check(top.contains("starexx.minecraft/config")
                && top.contains("starexx.minecraft/minecraft"), "listed");
        for (String made : new String[] {"minecraft", "config", "cache", "other"}) {
            check(top.contains("starexx.minecraft/" + made), made + " is made to copy into");
        }
        check(!top.contains("starexx.minecraft/accounts") && !top.contains("starexx.minecraft/native")
                && !top.contains("starexx.minecraft/horizon-control.json"),
                "the private ones are not listed");
        check(!new File(root, "diagnostic").exists(),
                "the game makes its own logs folders");
        write(new File(root, "diagnostic/logs/latest.log"), "log");
        write(new File(root, "diagnostic/reports/crash-1.txt"), "crash");
        top = folder.children("starexx.minecraft");
        check(top.contains("starexx.minecraft/diagnostic"), "logs listed");
        check(!top.contains("starexx.minecraft/accounts") && !top.contains("starexx.minecraft/native"),
                "still no accounts or native builds");
        check(folder.children("starexx.minecraft/diagnostic/logs")
                .contains("starexx.minecraft/diagnostic/logs/latest.log"), "a log listed");
        check(read(folder.file("starexx.minecraft/diagnostic/logs/latest.log")).equals("log"),
                "a log read");
        check(read(folder.file("starexx.minecraft/diagnostic/reports/crash-1.txt")).equals("crash"),
                "a crash read");
        for (final String id : new String[] {"starexx.minecraft/diagnostic"}) {
            check(folder.fixed(id), id + " is fixed");
            refused(id + " keeps its name", new Action() {
                @Override
                public void run() throws IOException {
                    folder.rename(id, "accounts");
                }
            });
            refused(id + " stays", new Action() {
                @Override
                public void run() throws IOException {
                    folder.delete(id);
                }
            });
        }
        check(new File(root, "diagnostic/logs/latest.log").isFile()
                && new File(root, "diagnostic/reports/crash-1.txt").isFile(), "not deleted");
        refused("no way from the logs to the accounts", new Action() {
            @Override
            public void run() throws IOException {
                folder.file("starexx.minecraft/diagnostic/logs/../../accounts/account.json");
            }
        });
        check(!folder.takesNew("starexx.minecraft")
                && folder.takesNew("starexx.minecraft/minecraft"), "the top is closed");
        refused("nothing new at the top", new Action() {
            @Override
            public void run() throws IOException {
                folder.create("starexx.minecraft", "accounts", true);
            }
        });
        check(folder.fixed("starexx.minecraft/minecraft")
                && folder.fixed("starexx.minecraft/config"), "fixed");
        check(!folder.fixed("starexx.minecraft/minecraft/worlds/World"), "a world is the player's");
        refused("the top keeps its names", new Action() {
            @Override
            public void run() throws IOException {
                folder.rename("starexx.minecraft/minecraft", "accounts");
            }
        });
        refused("the top stays", new Action() {
            @Override
            public void run() throws IOException {
                folder.delete("starexx.minecraft/minecraft");
            }
        });
        refused("no way out by a new name", new Action() {
            @Override
            public void run() throws IOException {
                folder.rename("starexx.minecraft/minecraft/worlds/World", "../../../accounts");
            }
        });
        refused("no way out by a new document", new Action() {
            @Override
            public void run() throws IOException {
                folder.create("starexx.minecraft/minecraft/worlds", "../../../accounts/new", false);
            }
        });
        String copy = folder.create("starexx.minecraft/minecraft/worlds", "Copied", true);
        check(new File(root, "minecraft/worlds/Copied").isDirectory()
                && copy.equals("starexx.minecraft/minecraft/worlds/Copied"), "a world copied in");
        check(read(new File(root, "accounts/account.json")).equals("token"), "accounts untouched");
    }

    /** The shared folder: all of it the player's, nothing lost to a name. */
    private static void sharedFolder(File root) throws IOException {
        final GameFolder folder = new GameFolder(root, false);
        root.mkdirs();
        check(folder.takesNew("starexx.minecraft") && folder.fixed("starexx.minecraft"),
                "the root stays, takes new");
        check(!folder.fixed("starexx.minecraft/minecraft"), "the rest is the player's");
        check(folder.create("starexx.minecraft", "pack.zip", false)
                .equals("starexx.minecraft/pack.zip"), "new file");
        write(new File(root, "pack.zip"), "first");
        check(folder.create("starexx.minecraft", "pack.zip", false)
                .equals("starexx.minecraft/pack (1).zip"), "a taken name gets another");
        check(folder.create("starexx.minecraft", "pack.zip", false)
                .equals("starexx.minecraft/pack (2).zip"), "and another");
        check(read(new File(root, "pack.zip")).equals("first"), "not written over");
        check(folder.create("starexx.minecraft", "minecraft", true)
                .equals("starexx.minecraft/minecraft"), "new folder");
        check(folder.create("starexx.minecraft", "minecraft", true)
                .equals("starexx.minecraft/minecraft (1)"), "taken too");
        check(folder.create("starexx.minecraft", ".nomedia", false)
                .equals("starexx.minecraft/.nomedia"), "a dot file");
        check(folder.create("starexx.minecraft", ".nomedia", false)
                .equals("starexx.minecraft/.nomedia (1)"), "a dot is no extension");
        for (final String name : new String[] {"", ".", "..", "a/b", "../x", "a\\b", "a\0b"}) {
            refused("the name \"" + name + "\" is out", new Action() {
                @Override
                public void run() throws IOException {
                    folder.create("starexx.minecraft", name, false);
                }
            });
            refused("the name \"" + name + "\" is out", new Action() {
                @Override
                public void run() throws IOException {
                    folder.rename("starexx.minecraft/pack.zip", name);
                }
            });
        }
        refused("not into a file", new Action() {
            @Override
            public void run() throws IOException {
                folder.create("starexx.minecraft/pack.zip", "x", false);
            }
        });
        refused("a rename does not write over", new Action() {
            @Override
            public void run() throws IOException {
                folder.rename("starexx.minecraft/pack (1).zip", "pack.zip");
            }
        });
        check(read(new File(root, "pack.zip")).equals("first"), "still the first");
        check(folder.rename("starexx.minecraft/pack (1).zip", "other.zip")
                .equals("starexx.minecraft/other.zip"), "renamed");
        check(new File(root, "other.zip").isFile() && !new File(root, "pack (1).zip").exists(),
                "renamed on disk");
        write(new File(root, "minecraft/worlds/World/region/r.0.0.mca"), "chunks");
        check(folder.rename("starexx.minecraft/minecraft/worlds/World", "Renamed")
                .equals("starexx.minecraft/minecraft/worlds/Renamed"), "a folder renamed");
        check(new File(root, "minecraft/worlds/Renamed/region/r.0.0.mca").isFile(),
                "with what it holds");
        folder.delete("starexx.minecraft/other.zip");
        check(!new File(root, "other.zip").exists(), "a file deleted");
        folder.delete("starexx.minecraft/minecraft/worlds/Renamed");
        check(!new File(root, "minecraft/worlds/Renamed").exists(), "a full folder deleted");
        check(new File(root, "minecraft/worlds").isDirectory(), "not its parent");
        refused("the root stays", new Action() {
            @Override
            public void run() throws IOException {
                folder.delete("starexx.minecraft");
            }
        });
        refused("the root keeps its name", new Action() {
            @Override
            public void run() throws IOException {
                folder.rename("starexx.minecraft", "other");
            }
        });
        refused("nothing to delete", new Action() {
            @Override
            public void run() throws IOException {
                folder.delete("starexx.minecraft/none");
            }
        });
    }

    /** A link in the folder is not followed by anything here. */
    private static void links(File work) throws IOException {
        File root = new File(work, "root");
        File outside = new File(work, "outside");
        write(new File(outside, "secret"), "secret");
        write(new File(root, "minecraft/worlds/World/level.dat"), "world");
        Path toFolder = new File(root, "minecraft/worlds/link").toPath();
        try {
            Files.createSymbolicLink(toFolder, outside.toPath().toAbsolutePath());
        } catch (IOException | UnsupportedOperationException e) {
            System.out.println("symlinks skipped");
            return;
        }
        Files.createSymbolicLink(new File(root, "minecraft/worlds/World/file-link").toPath(),
                new File(outside, "secret").toPath().toAbsolutePath());
        Files.createSymbolicLink(new File(root, "minecraft/worlds/World/folder-link").toPath(),
                outside.toPath().toAbsolutePath());
        final GameFolder folder = new GameFolder(root, false);
        for (final String id : new String[] {
            "starexx.minecraft/minecraft/worlds/link",
            "starexx.minecraft/minecraft/worlds/link/secret",
            "starexx.minecraft/minecraft/worlds/World/file-link",
        }) {
            refused(id + " is a link", new Action() {
                @Override
                public void run() throws IOException {
                    folder.file(id);
                }
            });
        }
        check(!folder.children("starexx.minecraft/minecraft/worlds")
                .contains("starexx.minecraft/minecraft/worlds/link"), "not listed");
        List<String> world = folder.children("starexx.minecraft/minecraft/worlds/World");
        check(world.size() == 1
                && world.contains("starexx.minecraft/minecraft/worlds/World/level.dat"),
                "not listed");
        check(!folder.isChild("starexx.minecraft", "starexx.minecraft/minecraft/worlds/link/secret"),
                "not a child");
        refused("no new document through a link", new Action() {
            @Override
            public void run() throws IOException {
                folder.create("starexx.minecraft/minecraft/worlds/link", "new", false);
            }
        });
        check(!new File(outside, "new").exists(), "nothing made outside");
        refused("no rename onto a link", new Action() {
            @Override
            public void run() throws IOException {
                folder.rename("starexx.minecraft/minecraft/worlds/World", "link");
            }
        });
        refused("a link is no document to delete", new Action() {
            @Override
            public void run() throws IOException {
                folder.delete("starexx.minecraft/minecraft/worlds/link");
            }
        });
        folder.delete("starexx.minecraft/minecraft/worlds/World");
        check(!new File(root, "minecraft/worlds/World").exists(),
                "the folder with links deleted");
        check(read(new File(outside, "secret")).equals("secret"), "what they point to stays");
        // A folder swapped for a link: its top too.
        File swapped = new File(work, "swapped");
        Files.createSymbolicLink(swapped.toPath(), outside.toPath().toAbsolutePath());
        final GameFolder linked = new GameFolder(swapped, false);
        refused("a game folder that is a link", new Action() {
            @Override
            public void run() throws IOException {
                linked.file("starexx.minecraft");
            }
        });
    }
}
