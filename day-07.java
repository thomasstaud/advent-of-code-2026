import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

class Main {
    HashMap<String, List<Location>> locations = new HashMap<>();
    HashMap<String, Set<String>> aliases = new HashMap<>();

    abstract class Location {
        String label;

        Location(String label) {
            this.label = label;
        }

        abstract int[] getCoords();
    }

    class ConcreteLocation extends Location {
        int x, y;

        ConcreteLocation(String label, int x, int y) {
            super(label);
            this.x = x;
            this.y = y;
        }

        int[] getCoords() {
            return new int[] { x, y };
        }

        @Override
        public boolean equals(Object obj) {
            if (!(obj instanceof ConcreteLocation))
                return false;
            ConcreteLocation other = (ConcreteLocation) obj;
            return x == other.x && y == other.y;
        }
    }

    class DeltaLocation extends Location {
        int deltaX, deltaY;
        String referenceLabel;

        DeltaLocation(String label, int deltaX, int deltaY, String referenceLabel) {
            super(label);
            this.deltaX = deltaX;
            this.deltaY = deltaY;
            this.referenceLabel = referenceLabel;
        }

        int[] getCoords() {
            int[] referenceCoords = findCoords(referenceLabel);
            return new int[] { referenceCoords[0] + deltaX, referenceCoords[1] + deltaY };
        }

        @Override
        public boolean equals(Object obj) {
            if (!(obj instanceof DeltaLocation))
                return false;
            DeltaLocation other = (DeltaLocation) obj;
            return deltaX == other.deltaX && deltaY == other.deltaY && referenceLabel.equals(other.referenceLabel);
        }
    }

    class BetweenLocation extends Location {
        String label1, label2;

        BetweenLocation(String label, String label1, String label2) {
            super(label);
            this.label1 = label1;
            this.label2 = label2;
        }

        int[] getCoords() {
            int[] coords1 = findCoords(label1);
            int[] coords2 = findCoords(label2);
            return new int[] { (coords1[0] + coords2[0]) / 2, (coords1[1] + coords2[1]) / 2 };
        }

        @Override
        public boolean equals(Object obj) {
            if (!(obj instanceof BetweenLocation))
                return false;
            BetweenLocation other = (BetweenLocation) obj;
            return label1.equals(other.label1) && label2.equals(other.label2);
        }
    }

    int[] findCoords(String label) {
        return findCoords(label, new ArrayList<>(), false);
    }

    // i think the path is not necessary here
    int[] findCoords(String label, List<String> path, boolean aliased) {
        if (path.contains(label))
            return null;
        else
            path.add(label);

        for (var location : locations.get(label)) {
            try {
                int[] coords = location.getCoords();
                return coords;
            } catch (NullPointerException e) {
            }
        }

        if (!aliased) {
            for (var alias : aliases.getOrDefault(label, Set.of())) {
                if (label.equals(alias))
                    continue;
                int[] coords = findCoords(alias, path, true);
                if (coords != null)
                    return coords;
            }
        }

        System.out.println("Couldn't find coordinates for " + label);
        return null;
    }

    Location parseLocation(String line) {
        var words = line.split(" ");
        String label = line.substring(0, line.indexOf(' '));

        if ("at".equals(words[2])) {
            var v = words[3].split(",");
            return new ConcreteLocation(label, Integer.parseInt(v[0]), Integer.parseInt(v[1]));
        } else if ("from".equals(words[3])) {
            var v = words[2].split(",");
            return new DeltaLocation(label, Integer.parseInt(v[0]), Integer.parseInt(v[1]), words[4]);
        } else if ("between".equals(words[2])) {
            return new BetweenLocation(label, words[3], words[5]);
        }

        System.out.println("ohje");
        System.exit(1);
        return null;
    }

    void main(String[] args) throws Exception {
        Files.lines(Path.of("input/day-07/input.txt"))
                .forEach((line) -> {
                    Location l = parseLocation(line);
                    locations.putIfAbsent(l.label, new ArrayList<>());
                    locations.get(l.label).add(l);
                });

        int[] coords = findCoords("SHOVEL");
        System.out.printf("--- Part One ---\n%d,%d\n", coords[0], coords[1]);

        findAliases();
        System.out.println(aliases);
        coords = findCoords("KC");

        // problem: we have some important intermediate locations that we can't locate
        // H, for example
        coords = findCoords("X");
        System.out.printf("--- Part Two ---\n%d,%d\n", coords[0], coords[1]);
    }

    void findAliases() {
        for (var e1 : locations.entrySet()) {
            for (var e2 : locations.entrySet()) {
                if (e1 == e2)
                    continue;

                for (Location l1 : e1.getValue()) {
                    for (Location l2 : e2.getValue()) {
                        // maybe i'm adding reflexive aliases here, but i don't care
                        if (!l1.label.equals(l2.label) && l1.equals(l2)) {
                            aliases.putIfAbsent(l1.label, new HashSet<>());
                            aliases.putIfAbsent(l2.label, new HashSet<>());
                            // add existing transitive aliases
                            aliases.get(l1.label).addAll(aliases.getOrDefault(l2.label, Set.of()));
                            aliases.get(l2.label).addAll(aliases.getOrDefault(l1.label, Set.of()));
                            // add new aliases
                            aliases.get(l1.label).add(l2.label);
                            aliases.get(l2.label).add(l1.label);
                        }
                    }
                }
            }
        }
    }
}