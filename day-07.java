import java.awt.image.BufferedImage;
import java.awt.image.WritableRaster;
import java.io.File;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;

import javax.imageio.ImageIO;

class Main {
    HashMap<String, Location> locations = new HashMap<>();

    abstract class Location {
        String label;

        public Location(String label) {
            this.label = label;
        }

        public abstract int[] getCoords();
    }

    class ConcreteLocation extends Location {
        int x, y;

        public ConcreteLocation(String label, int x, int y) {
            super(label);
            this.x = x;
            this.y = y;
        }

        public int[] getCoords() {
            return new int[] { x, y };
        }
    }

    class DeltaLocation extends Location {
        int deltaX, deltaY;
        String referenceLabel;

        public DeltaLocation(String label, int deltaX, int deltaY, String referenceLabel) {
            super(label);
            this.deltaX = deltaX;
            this.deltaY = deltaY;
            this.referenceLabel = referenceLabel;
        }

        public int[] getCoords() {
            int[] referenceCoords = locations.get(referenceLabel).getCoords();
            return new int[] { referenceCoords[0] + deltaX, referenceCoords[1] + deltaY };
        }
    }

    class BetweenLocation extends Location {
        String label1, label2;

        public BetweenLocation(String label, String label1, String label2) {
            super(label);
            this.label1 = label1;
            this.label2 = label2;
        }

        public int[] getCoords() {
            int[] coords1 = locations.get(label1).getCoords();
            int[] coords2 = locations.get(label2).getCoords();
            return new int[] { (coords1[0] + coords2[0]) / 2, (coords1[1] + coords2[1]) / 2 };
        }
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

                    if ("X".equals(l.label))
                        System.out.println("hans");

                    locations.put(l.label, l);
                });

        int[] coords = locations.get("SHOVEL").getCoords();
        System.out.printf("--- Part One ---\n%d,%d\n", coords[0], coords[1]);

        /*
         * This ain't it
         * 
         * coords = locations.get("X").getCoords();
         * System.out.printf("--- Part Two ---\n%d,%d\n", coords[0], coords[1]);
         */

        BufferedImage image = new BufferedImage(10000, 10000, BufferedImage.TYPE_INT_RGB);
        WritableRaster raster = image.getRaster();
        int[] square = new int[300];
        Arrays.fill(square, 0xFF);
        locations.values().forEach((Location l) -> {
            try {
                int[] c = l.getCoords();
                if ("NPSJ".equals(l.label))
                    raster.setPixels(c[0] / 3, c[1] / 3, 5, 5, square);
            } catch (NullPointerException _) {
                System.out.println("can't find " + l.label);
            }
        });
        ImageIO.write(image, "png", new File("out.png"));

        coords = locations.get("NPSJ").getCoords();
        System.out.printf("--- Part Two ---\n%d,%d\n", coords[0], coords[1]);
    }
}