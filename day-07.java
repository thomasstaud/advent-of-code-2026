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

        abstract int[] getCoords(List<String> path);
    }

    class ConcreteLocation extends Location {
        int x, y;

        ConcreteLocation(String label, int x, int y) {
            super(label);
            this.x = x;
            this.y = y;
        }

        int[] getCoords(List<String> path) {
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

        int[] getCoords(List<String> path) {
            int[] referenceCoords = findCoords(referenceLabel, path, false);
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

        int[] getCoords(List<String> path) {
            int[] coords1 = findCoords(label1, path, false);
            int[] coords2 = findCoords(label2, path, false);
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

    class ProjectionLocation extends Location {
        String source, center;

        ProjectionLocation(String label, String source, String center) {
            super(label);
            this.source = source;
            this.center = center;
        }

        int[] getCoords(List<String> path) {
            int[] coords1 = findCoords(center, path, false);
            int[] coords2 = findCoords(source, path, false);
            return new int[] { 2 * coords1[0] - coords2[0], 2 * coords1[1] - coords2[1] };
        }

        @Override
        public boolean equals(Object obj) {
            if (!(obj instanceof ProjectionLocation))
                return false;
            ProjectionLocation other = (ProjectionLocation) obj;
            return source.equals(other.source) && center.equals(other.center);
        }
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

        // findAliases();
        // System.out.println(aliases.size());
        // System.out.println(aliases.get("KC"));
        // findDeltaDupes();
        // System.out.println(aliases.size());
        // System.out.println(aliases.get("KC"));
        // findBetweenDupes();
        // System.out.println(aliases.size());
        // System.out.println(aliases.get("KC"));

        invertDeltas();
        deriveProjections();
        findAllAliases();
        System.out.println(aliases.size());
        invertDeltas();
        deriveProjections();
        findAllAliases();
        System.out.println(aliases.size());

        // problem: we have some important intermediate locations that we can't locate
        // H, for example
        coords = findCoords("X");
        // System.out.printf("--- Part Two ---\n%d,%d\n", coords[0], coords[1]);
    }

    // this is obviously valid
    void invertDeltas() {
        List<Location> ls = new ArrayList<>();
        locations.values().forEach((l) -> ls.addAll(l));
        ls.stream().forEach((l) -> {
            // create the inverted delta
            if (l instanceof DeltaLocation d) {
                locations.putIfAbsent(d.referenceLabel, new ArrayList<>());
                locations.get(d.referenceLabel).add(new DeltaLocation(d.referenceLabel, -d.deltaX, -d.deltaY, d.label));
            }
        });
    }

    // this is also valid
    void deriveProjections() {
        List<Location> ls = new ArrayList<>();
        locations.values().forEach((l) -> ls.addAll(l));
        ls.stream().forEach((l) -> {
            // create the inverted delta
            if (l instanceof BetweenLocation d) {
                locations.putIfAbsent(d.label1, new ArrayList<>());
                locations.get(d.label1).add(new ProjectionLocation(d.label1, d.label2, d.label));
                locations.putIfAbsent(d.label2, new ArrayList<>());
                locations.get(d.label2).add(new ProjectionLocation(d.label2, d.label1, d.label));
            }
        });
    }

    // the ultimate prune method:
    // just cross compare all locations and check if any alias condition is
    // fulfilled
    void findAllAliases() {
        for (var e1 : locations.entrySet()) {
            for (var e2 : locations.entrySet()) {
                for (Location l1 : e1.getValue()) {
                    for (Location l2 : e2.getValue()) {
                        if (l1 == l2)
                            continue;

                        // check 1: locations are straight up the same
                        if (!l1.label.equals(l2.label) && l1.equals(l2)) {
                            addAliases(l1.label, l2.label);
                        }

                        // check 2: delta dupe
                        if (l1 instanceof DeltaLocation d1 && l2 instanceof DeltaLocation d2) {
                            if (d1.deltaX == d2.deltaX && d1.deltaY == d2.deltaY) {
                                addAliases(d1.referenceLabel, d2.referenceLabel);
                            }
                        }

                        // check 3: between dupe
                        if (l1 instanceof BetweenLocation b1 && l2 instanceof BetweenLocation b2) {
                            if (b1.label1.equals(b2.label1)) {
                                addAliases(b1.label2, b2.label2);
                            } else if (b1.label1.equals(b2.label2)) {
                                addAliases(b1.label2, b2.label1);
                            } else if (b1.label2.equals(b2.label1)) {
                                addAliases(b1.label1, b2.label2);
                            } else if (b1.label2.equals(b2.label2)) {
                                addAliases(b1.label1, b2.label1);
                            }
                        }
                    }
                }
            }
        }
    }

    int[] findCoords(String label) {
        return findCoords(label, new ArrayList<>(), false);
    }

    // i think the path is not necessary here
    int[] findCoords(String label, List<String> path, boolean aliased) {
        if (path.contains(label))
            return null;
        path.add(label);

        for (var location : locations.getOrDefault(label, List.of())) {
            try {
                int[] coords = location.getCoords(path);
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

    // i don't care about adding reflexive aliases
    void addAliases(String l1, String l2) {
        aliases.putIfAbsent(l1, new HashSet<>());
        aliases.putIfAbsent(l2, new HashSet<>());
        // add new aliases
        aliases.get(l1).add(l2);
        aliases.get(l2).add(l1);
        // update transitive aliases
        List<String> existing1 = new ArrayList<>(aliases.get(l1));
        List<String> existing2 = new ArrayList<>(aliases.get(l2));
        existing1.forEach((l) -> {
            aliases.get(l).add(l2);
            aliases.get(l).addAll(existing2);
        });
        existing2.forEach((l) -> {
            aliases.get(l).add(l1);
            aliases.get(l).addAll(existing1);
        });
    }
}