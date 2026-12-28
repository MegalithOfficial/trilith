// Made by import.py.

use super::Icon;

#[allow(missing_docs)]
impl Icon {
    pub const ACORN: Self = Self("acorn");
    pub const ADDRESS_BOOK: Self = Self("address-book");
    pub const ADDRESS_BOOK_TABS: Self = Self("address-book-tabs");
    pub const AIR_TRAFFIC_CONTROL: Self = Self("air-traffic-control");
    pub const AIRPLANE: Self = Self("airplane");
    pub const AIRPLANE_IN_FLIGHT: Self = Self("airplane-in-flight");
    pub const AIRPLANE_LANDING: Self = Self("airplane-landing");
    pub const AIRPLANE_TAKEOFF: Self = Self("airplane-takeoff");
    pub const AIRPLANE_TAXIING: Self = Self("airplane-taxiing");
    pub const AIRPLANE_TILT: Self = Self("airplane-tilt");
    pub const AIRPLAY: Self = Self("airplay");
    pub const ALARM: Self = Self("alarm");
    pub const ALIEN: Self = Self("alien");
    pub const ALIGN_BOTTOM: Self = Self("align-bottom");
    pub const ALIGN_BOTTOM_SIMPLE: Self = Self("align-bottom-simple");
    pub const ALIGN_CENTER_HORIZONTAL: Self = Self("align-center-horizontal");
    pub const ALIGN_CENTER_HORIZONTAL_SIMPLE: Self = Self("align-center-horizontal-simple");
    pub const ALIGN_CENTER_VERTICAL: Self = Self("align-center-vertical");
    pub const ALIGN_CENTER_VERTICAL_SIMPLE: Self = Self("align-center-vertical-simple");
    pub const ALIGN_LEFT: Self = Self("align-left");
    pub const ALIGN_LEFT_SIMPLE: Self = Self("align-left-simple");
    pub const ALIGN_RIGHT: Self = Self("align-right");
    pub const ALIGN_RIGHT_SIMPLE: Self = Self("align-right-simple");
    pub const ALIGN_TOP: Self = Self("align-top");
    pub const ALIGN_TOP_SIMPLE: Self = Self("align-top-simple");
    pub const AMBULANCE: Self = Self("ambulance");
    pub const ANCHOR: Self = Self("anchor");
    pub const ANCHOR_SIMPLE: Self = Self("anchor-simple");
    pub const ANGLE: Self = Self("angle");
    pub const APERTURE: Self = Self("aperture");
    pub const APP_WINDOW: Self = Self("app-window");
    pub const APPROXIMATE_EQUALS: Self = Self("approximate-equals");
    pub const ARCHIVE: Self = Self("archive");
    pub const ARMCHAIR: Self = Self("armchair");
    pub const ARROW_ARC_LEFT: Self = Self("arrow-arc-left");
    pub const ARROW_ARC_RIGHT: Self = Self("arrow-arc-right");
    pub const ARROW_BEND_DOUBLE_UP_LEFT: Self = Self("arrow-bend-double-up-left");
    pub const ARROW_BEND_DOUBLE_UP_RIGHT: Self = Self("arrow-bend-double-up-right");
    pub const ARROW_BEND_DOWN_LEFT: Self = Self("arrow-bend-down-left");
    pub const ARROW_BEND_DOWN_RIGHT: Self = Self("arrow-bend-down-right");
    pub const ARROW_BEND_LEFT_DOWN: Self = Self("arrow-bend-left-down");
    pub const ARROW_BEND_LEFT_UP: Self = Self("arrow-bend-left-up");
    pub const ARROW_BEND_RIGHT_DOWN: Self = Self("arrow-bend-right-down");
    pub const ARROW_BEND_RIGHT_UP: Self = Self("arrow-bend-right-up");
    pub const ARROW_BEND_UP_LEFT: Self = Self("arrow-bend-up-left");
    pub const ARROW_BEND_UP_RIGHT: Self = Self("arrow-bend-up-right");
    pub const ARROW_CIRCLE_DOWN: Self = Self("arrow-circle-down");
    pub const ARROW_CIRCLE_DOWN_LEFT: Self = Self("arrow-circle-down-left");
    pub const ARROW_CIRCLE_DOWN_RIGHT: Self = Self("arrow-circle-down-right");
    pub const ARROW_CIRCLE_LEFT: Self = Self("arrow-circle-left");
    pub const ARROW_CIRCLE_RIGHT: Self = Self("arrow-circle-right");
    pub const ARROW_CIRCLE_UP: Self = Self("arrow-circle-up");
    pub const ARROW_CIRCLE_UP_LEFT: Self = Self("arrow-circle-up-left");
    pub const ARROW_CIRCLE_UP_RIGHT: Self = Self("arrow-circle-up-right");
    pub const ARROW_CLOCKWISE: Self = Self("arrow-clockwise");
    pub const ARROW_COUNTER_CLOCKWISE: Self = Self("arrow-counter-clockwise");
    pub const ARROW_DOWN: Self = Self("arrow-down");
    pub const ARROW_DOWN_LEFT: Self = Self("arrow-down-left");
    pub const ARROW_DOWN_RIGHT: Self = Self("arrow-down-right");
    pub const ARROW_ELBOW_DOWN_LEFT: Self = Self("arrow-elbow-down-left");
    pub const ARROW_ELBOW_DOWN_RIGHT: Self = Self("arrow-elbow-down-right");
    pub const ARROW_ELBOW_LEFT: Self = Self("arrow-elbow-left");
    pub const ARROW_ELBOW_LEFT_DOWN: Self = Self("arrow-elbow-left-down");
    pub const ARROW_ELBOW_LEFT_UP: Self = Self("arrow-elbow-left-up");
    pub const ARROW_ELBOW_RIGHT: Self = Self("arrow-elbow-right");
    pub const ARROW_ELBOW_RIGHT_DOWN: Self = Self("arrow-elbow-right-down");
    pub const ARROW_ELBOW_RIGHT_UP: Self = Self("arrow-elbow-right-up");
    pub const ARROW_ELBOW_UP_LEFT: Self = Self("arrow-elbow-up-left");
    pub const ARROW_ELBOW_UP_RIGHT: Self = Self("arrow-elbow-up-right");
    pub const ARROW_FAT_DOWN: Self = Self("arrow-fat-down");
    pub const ARROW_FAT_LEFT: Self = Self("arrow-fat-left");
    pub const ARROW_FAT_LINE_DOWN: Self = Self("arrow-fat-line-down");
    pub const ARROW_FAT_LINE_LEFT: Self = Self("arrow-fat-line-left");
    pub const ARROW_FAT_LINE_RIGHT: Self = Self("arrow-fat-line-right");
    pub const ARROW_FAT_LINE_UP: Self = Self("arrow-fat-line-up");
    pub const ARROW_FAT_LINES_DOWN: Self = Self("arrow-fat-lines-down");
    pub const ARROW_FAT_LINES_LEFT: Self = Self("arrow-fat-lines-left");
    pub const ARROW_FAT_LINES_RIGHT: Self = Self("arrow-fat-lines-right");
    pub const ARROW_FAT_LINES_UP: Self = Self("arrow-fat-lines-up");
    pub const ARROW_FAT_RIGHT: Self = Self("arrow-fat-right");
    pub const ARROW_FAT_UP: Self = Self("arrow-fat-up");
    pub const ARROW_LEFT: Self = Self("arrow-left");
    pub const ARROW_LINE_DOWN: Self = Self("arrow-line-down");
    pub const ARROW_LINE_DOWN_LEFT: Self = Self("arrow-line-down-left");
    pub const ARROW_LINE_DOWN_RIGHT: Self = Self("arrow-line-down-right");
    pub const ARROW_LINE_LEFT: Self = Self("arrow-line-left");
    pub const ARROW_LINE_RIGHT: Self = Self("arrow-line-right");
    pub const ARROW_LINE_UP: Self = Self("arrow-line-up");
    pub const ARROW_LINE_UP_LEFT: Self = Self("arrow-line-up-left");
    pub const ARROW_LINE_UP_RIGHT: Self = Self("arrow-line-up-right");
    pub const ARROW_RIGHT: Self = Self("arrow-right");
    pub const ARROW_SQUARE_DOWN: Self = Self("arrow-square-down");
    pub const ARROW_SQUARE_DOWN_LEFT: Self = Self("arrow-square-down-left");
    pub const ARROW_SQUARE_DOWN_RIGHT: Self = Self("arrow-square-down-right");
    pub const ARROW_SQUARE_IN: Self = Self("arrow-square-in");
    pub const ARROW_SQUARE_LEFT: Self = Self("arrow-square-left");
    pub const ARROW_SQUARE_OUT: Self = Self("arrow-square-out");
    pub const ARROW_SQUARE_RIGHT: Self = Self("arrow-square-right");
    pub const ARROW_SQUARE_UP: Self = Self("arrow-square-up");
    pub const ARROW_SQUARE_UP_LEFT: Self = Self("arrow-square-up-left");
    pub const ARROW_SQUARE_UP_RIGHT: Self = Self("arrow-square-up-right");
    pub const ARROW_U_DOWN_LEFT: Self = Self("arrow-u-down-left");
    pub const ARROW_U_DOWN_RIGHT: Self = Self("arrow-u-down-right");
    pub const ARROW_U_LEFT_DOWN: Self = Self("arrow-u-left-down");
    pub const ARROW_U_LEFT_UP: Self = Self("arrow-u-left-up");
    pub const ARROW_U_RIGHT_DOWN: Self = Self("arrow-u-right-down");
    pub const ARROW_U_RIGHT_UP: Self = Self("arrow-u-right-up");
    pub const ARROW_U_UP_LEFT: Self = Self("arrow-u-up-left");
    pub const ARROW_U_UP_RIGHT: Self = Self("arrow-u-up-right");
    pub const ARROW_UP: Self = Self("arrow-up");
    pub const ARROW_UP_LEFT: Self = Self("arrow-up-left");
    pub const ARROW_UP_RIGHT: Self = Self("arrow-up-right");
    pub const ARROWS_CLOCKWISE: Self = Self("arrows-clockwise");
    pub const ARROWS_COUNTER_CLOCKWISE: Self = Self("arrows-counter-clockwise");
    pub const ARROWS_DOWN_UP: Self = Self("arrows-down-up");
    pub const ARROWS_HORIZONTAL: Self = Self("arrows-horizontal");
    pub const ARROWS_IN: Self = Self("arrows-in");
    pub const ARROWS_IN_CARDINAL: Self = Self("arrows-in-cardinal");
    pub const ARROWS_IN_LINE_HORIZONTAL: Self = Self("arrows-in-line-horizontal");
    pub const ARROWS_IN_LINE_VERTICAL: Self = Self("arrows-in-line-vertical");
    pub const ARROWS_IN_SIMPLE: Self = Self("arrows-in-simple");
    pub const ARROWS_LEFT_RIGHT: Self = Self("arrows-left-right");
    pub const ARROWS_MERGE: Self = Self("arrows-merge");
    pub const ARROWS_OUT: Self = Self("arrows-out");
    pub const ARROWS_OUT_CARDINAL: Self = Self("arrows-out-cardinal");
    pub const ARROWS_OUT_LINE_HORIZONTAL: Self = Self("arrows-out-line-horizontal");
    pub const ARROWS_OUT_LINE_VERTICAL: Self = Self("arrows-out-line-vertical");
    pub const ARROWS_OUT_SIMPLE: Self = Self("arrows-out-simple");
    pub const ARROWS_SPLIT: Self = Self("arrows-split");
    pub const ARROWS_VERTICAL: Self = Self("arrows-vertical");
    pub const ARTICLE: Self = Self("article");
    pub const ARTICLE_MEDIUM: Self = Self("article-medium");
    pub const ARTICLE_NY_TIMES: Self = Self("article-ny-times");
    pub const ASCLEPIUS: Self = Self("asclepius");
    pub const ASTERISK: Self = Self("asterisk");
    pub const ASTERISK_SIMPLE: Self = Self("asterisk-simple");
    pub const AT: Self = Self("at");
    pub const ATOM: Self = Self("atom");
    pub const AVOCADO: Self = Self("avocado");
    pub const AXE: Self = Self("axe");
    pub const BABY: Self = Self("baby");
    pub const BABY_CARRIAGE: Self = Self("baby-carriage");
    pub const BACKPACK: Self = Self("backpack");
    pub const BACKSPACE: Self = Self("backspace");
    pub const BAG: Self = Self("bag");
    pub const BAG_SIMPLE: Self = Self("bag-simple");
    pub const BALLOON: Self = Self("balloon");
    pub const BANDAIDS: Self = Self("bandaids");
    pub const BANK: Self = Self("bank");
    pub const BARBELL: Self = Self("barbell");
    pub const BARCODE: Self = Self("barcode");
    pub const BARN: Self = Self("barn");
    pub const BARRICADE: Self = Self("barricade");
    pub const BASEBALL: Self = Self("baseball");
    pub const BASEBALL_CAP: Self = Self("baseball-cap");
    pub const BASEBALL_HELMET: Self = Self("baseball-helmet");
    pub const BASKET: Self = Self("basket");
    pub const BASKETBALL: Self = Self("basketball");
    pub const BATHTUB: Self = Self("bathtub");
    pub const BATTERY_CHARGING: Self = Self("battery-charging");
    pub const BATTERY_CHARGING_VERTICAL: Self = Self("battery-charging-vertical");
    pub const BATTERY_EMPTY: Self = Self("battery-empty");
    pub const BATTERY_FULL: Self = Self("battery-full");
    pub const BATTERY_HIGH: Self = Self("battery-high");
    pub const BATTERY_LOW: Self = Self("battery-low");
    pub const BATTERY_MEDIUM: Self = Self("battery-medium");
    pub const BATTERY_PLUS: Self = Self("battery-plus");
    pub const BATTERY_PLUS_VERTICAL: Self = Self("battery-plus-vertical");
    pub const BATTERY_VERTICAL_EMPTY: Self = Self("battery-vertical-empty");
    pub const BATTERY_VERTICAL_FULL: Self = Self("battery-vertical-full");
    pub const BATTERY_VERTICAL_HIGH: Self = Self("battery-vertical-high");
    pub const BATTERY_VERTICAL_LOW: Self = Self("battery-vertical-low");
    pub const BATTERY_VERTICAL_MEDIUM: Self = Self("battery-vertical-medium");
    pub const BATTERY_WARNING: Self = Self("battery-warning");
    pub const BATTERY_WARNING_VERTICAL: Self = Self("battery-warning-vertical");
    pub const BEACH_BALL: Self = Self("beach-ball");
    pub const BEANIE: Self = Self("beanie");
    pub const BED: Self = Self("bed");
    pub const BEER_BOTTLE: Self = Self("beer-bottle");
    pub const BEER_STEIN: Self = Self("beer-stein");
    pub const BELL: Self = Self("bell");
    pub const BELL_RINGING: Self = Self("bell-ringing");
    pub const BELL_SIMPLE: Self = Self("bell-simple");
    pub const BELL_SIMPLE_RINGING: Self = Self("bell-simple-ringing");
    pub const BELL_SIMPLE_SLASH: Self = Self("bell-simple-slash");
    pub const BELL_SIMPLE_Z: Self = Self("bell-simple-z");
    pub const BELL_SLASH: Self = Self("bell-slash");
    pub const BELL_Z: Self = Self("bell-z");
    pub const BELT: Self = Self("belt");
    pub const BEZIER_CURVE: Self = Self("bezier-curve");
    pub const BICYCLE: Self = Self("bicycle");
    pub const BINARY: Self = Self("binary");
    pub const BINOCULARS: Self = Self("binoculars");
    pub const BIOHAZARD: Self = Self("biohazard");
    pub const BIRD: Self = Self("bird");
    pub const BLUEPRINT: Self = Self("blueprint");
    pub const BLUETOOTH: Self = Self("bluetooth");
    pub const BLUETOOTH_CONNECTED: Self = Self("bluetooth-connected");
    pub const BLUETOOTH_SLASH: Self = Self("bluetooth-slash");
    pub const BLUETOOTH_X: Self = Self("bluetooth-x");
    pub const BOAT: Self = Self("boat");
    pub const BOMB: Self = Self("bomb");
    pub const BONE: Self = Self("bone");
    pub const BOOK: Self = Self("book");
    pub const BOOK_BOOKMARK: Self = Self("book-bookmark");
    pub const BOOK_OPEN: Self = Self("book-open");
    pub const BOOK_OPEN_TEXT: Self = Self("book-open-text");
    pub const BOOK_OPEN_USER: Self = Self("book-open-user");
    pub const BOOKMARK: Self = Self("bookmark");
    pub const BOOKMARK_SIMPLE: Self = Self("bookmark-simple");
    pub const BOOKMARKS: Self = Self("bookmarks");
    pub const BOOKMARKS_SIMPLE: Self = Self("bookmarks-simple");
    pub const BOOKS: Self = Self("books");
    pub const BOOT: Self = Self("boot");
    pub const BOULES: Self = Self("boules");
    pub const BOUNDING_BOX: Self = Self("bounding-box");
    pub const BOWL_FOOD: Self = Self("bowl-food");
    pub const BOWL_STEAM: Self = Self("bowl-steam");
    pub const BOWLING_BALL: Self = Self("bowling-ball");
    pub const BOX_ARROW_DOWN: Self = Self("box-arrow-down");
    pub const BOX_ARROW_UP: Self = Self("box-arrow-up");
    pub const BOXING_GLOVE: Self = Self("boxing-glove");
    pub const BRACKETS_ANGLE: Self = Self("brackets-angle");
    pub const BRACKETS_CURLY: Self = Self("brackets-curly");
    pub const BRACKETS_ROUND: Self = Self("brackets-round");
    pub const BRACKETS_SQUARE: Self = Self("brackets-square");
    pub const BRAIN: Self = Self("brain");
    pub const BRANDY: Self = Self("brandy");
    pub const BREAD: Self = Self("bread");
    pub const BRIDGE: Self = Self("bridge");
    pub const BRIEFCASE: Self = Self("briefcase");
    pub const BRIEFCASE_METAL: Self = Self("briefcase-metal");
    pub const BROADCAST: Self = Self("broadcast");
    pub const BROOM: Self = Self("broom");
    pub const BROWSER: Self = Self("browser");
    pub const BROWSERS: Self = Self("browsers");
    pub const BUG: Self = Self("bug");
    pub const BUG_BEETLE: Self = Self("bug-beetle");
    pub const BUG_DROID: Self = Self("bug-droid");
    pub const BUILDING: Self = Self("building");
    pub const BUILDING_APARTMENT: Self = Self("building-apartment");
    pub const BUILDING_OFFICE: Self = Self("building-office");
    pub const BUILDINGS: Self = Self("buildings");
    pub const BULLDOZER: Self = Self("bulldozer");
    pub const BUS: Self = Self("bus");
    pub const BUTTERFLY: Self = Self("butterfly");
    pub const CABLE_CAR: Self = Self("cable-car");
    pub const CACTUS: Self = Self("cactus");
    pub const CAKE: Self = Self("cake");
    pub const CALCULATOR: Self = Self("calculator");
    pub const CALENDAR: Self = Self("calendar");
    pub const CALENDAR_BLANK: Self = Self("calendar-blank");
    pub const CALENDAR_CHECK: Self = Self("calendar-check");
    pub const CALENDAR_DOT: Self = Self("calendar-dot");
    pub const CALENDAR_DOTS: Self = Self("calendar-dots");
    pub const CALENDAR_HEART: Self = Self("calendar-heart");
    pub const CALENDAR_MINUS: Self = Self("calendar-minus");
    pub const CALENDAR_PLUS: Self = Self("calendar-plus");
    pub const CALENDAR_SLASH: Self = Self("calendar-slash");
    pub const CALENDAR_STAR: Self = Self("calendar-star");
    pub const CALENDAR_X: Self = Self("calendar-x");
    pub const CALL_BELL: Self = Self("call-bell");
    pub const CAMERA: Self = Self("camera");
    pub const CAMERA_PLUS: Self = Self("camera-plus");
    pub const CAMERA_ROTATE: Self = Self("camera-rotate");
    pub const CAMERA_SLASH: Self = Self("camera-slash");
    pub const CAMPFIRE: Self = Self("campfire");
    pub const CAR: Self = Self("car");
    pub const CAR_BATTERY: Self = Self("car-battery");
    pub const CAR_PROFILE: Self = Self("car-profile");
    pub const CAR_SIMPLE: Self = Self("car-simple");
    pub const CARDHOLDER: Self = Self("cardholder");
    pub const CARDS: Self = Self("cards");
    pub const CARDS_THREE: Self = Self("cards-three");
    pub const CARET_CIRCLE_DOUBLE_DOWN: Self = Self("caret-circle-double-down");
    pub const CARET_CIRCLE_DOUBLE_LEFT: Self = Self("caret-circle-double-left");
    pub const CARET_CIRCLE_DOUBLE_RIGHT: Self = Self("caret-circle-double-right");
    pub const CARET_CIRCLE_DOUBLE_UP: Self = Self("caret-circle-double-up");
    pub const CARET_CIRCLE_DOWN: Self = Self("caret-circle-down");
    pub const CARET_CIRCLE_LEFT: Self = Self("caret-circle-left");
    pub const CARET_CIRCLE_RIGHT: Self = Self("caret-circle-right");
    pub const CARET_CIRCLE_UP: Self = Self("caret-circle-up");
    pub const CARET_CIRCLE_UP_DOWN: Self = Self("caret-circle-up-down");
    pub const CARET_DOUBLE_DOWN: Self = Self("caret-double-down");
    pub const CARET_DOUBLE_LEFT: Self = Self("caret-double-left");
    pub const CARET_DOUBLE_RIGHT: Self = Self("caret-double-right");
    pub const CARET_DOUBLE_UP: Self = Self("caret-double-up");
    pub const CARET_DOWN: Self = Self("caret-down");
    pub const CARET_LEFT: Self = Self("caret-left");
    pub const CARET_LINE_DOWN: Self = Self("caret-line-down");
    pub const CARET_LINE_LEFT: Self = Self("caret-line-left");
    pub const CARET_LINE_RIGHT: Self = Self("caret-line-right");
    pub const CARET_LINE_UP: Self = Self("caret-line-up");
    pub const CARET_RIGHT: Self = Self("caret-right");
    pub const CARET_UP: Self = Self("caret-up");
    pub const CARET_UP_DOWN: Self = Self("caret-up-down");
    pub const CARROT: Self = Self("carrot");
    pub const CASH_REGISTER: Self = Self("cash-register");
    pub const CASSETTE_TAPE: Self = Self("cassette-tape");
    pub const CASTLE_TURRET: Self = Self("castle-turret");
    pub const CAT: Self = Self("cat");
    pub const CELL_SIGNAL_FULL: Self = Self("cell-signal-full");
    pub const CELL_SIGNAL_HIGH: Self = Self("cell-signal-high");
    pub const CELL_SIGNAL_LOW: Self = Self("cell-signal-low");
    pub const CELL_SIGNAL_MEDIUM: Self = Self("cell-signal-medium");
    pub const CELL_SIGNAL_NONE: Self = Self("cell-signal-none");
    pub const CELL_SIGNAL_SLASH: Self = Self("cell-signal-slash");
    pub const CELL_SIGNAL_X: Self = Self("cell-signal-x");
    pub const CELL_TOWER: Self = Self("cell-tower");
    pub const CERTIFICATE: Self = Self("certificate");
    pub const CHAIR: Self = Self("chair");
    pub const CHALKBOARD: Self = Self("chalkboard");
    pub const CHALKBOARD_SIMPLE: Self = Self("chalkboard-simple");
    pub const CHALKBOARD_TEACHER: Self = Self("chalkboard-teacher");
    pub const CHAMPAGNE: Self = Self("champagne");
    pub const CHARGING_STATION: Self = Self("charging-station");
    pub const CHART_BAR: Self = Self("chart-bar");
    pub const CHART_BAR_HORIZONTAL: Self = Self("chart-bar-horizontal");
    pub const CHART_DONUT: Self = Self("chart-donut");
    pub const CHART_LINE: Self = Self("chart-line");
    pub const CHART_LINE_DOWN: Self = Self("chart-line-down");
    pub const CHART_LINE_UP: Self = Self("chart-line-up");
    pub const CHART_PIE: Self = Self("chart-pie");
    pub const CHART_PIE_SLICE: Self = Self("chart-pie-slice");
    pub const CHART_POLAR: Self = Self("chart-polar");
    pub const CHART_SCATTER: Self = Self("chart-scatter");
    pub const CHAT: Self = Self("chat");
    pub const CHAT_CENTERED: Self = Self("chat-centered");
    pub const CHAT_CENTERED_DOTS: Self = Self("chat-centered-dots");
    pub const CHAT_CENTERED_SLASH: Self = Self("chat-centered-slash");
    pub const CHAT_CENTERED_TEXT: Self = Self("chat-centered-text");
    pub const CHAT_CIRCLE: Self = Self("chat-circle");
    pub const CHAT_CIRCLE_DOTS: Self = Self("chat-circle-dots");
    pub const CHAT_CIRCLE_SLASH: Self = Self("chat-circle-slash");
    pub const CHAT_CIRCLE_TEXT: Self = Self("chat-circle-text");
    pub const CHAT_DOTS: Self = Self("chat-dots");
    pub const CHAT_SLASH: Self = Self("chat-slash");
    pub const CHAT_TEARDROP: Self = Self("chat-teardrop");
    pub const CHAT_TEARDROP_DOTS: Self = Self("chat-teardrop-dots");
    pub const CHAT_TEARDROP_SLASH: Self = Self("chat-teardrop-slash");
    pub const CHAT_TEARDROP_TEXT: Self = Self("chat-teardrop-text");
    pub const CHAT_TEXT: Self = Self("chat-text");
    pub const CHATS: Self = Self("chats");
    pub const CHATS_CIRCLE: Self = Self("chats-circle");
    pub const CHATS_TEARDROP: Self = Self("chats-teardrop");
    pub const CHECK: Self = Self("check");
    pub const CHECK_CIRCLE: Self = Self("check-circle");
    pub const CHECK_FAT: Self = Self("check-fat");
    pub const CHECK_SQUARE: Self = Self("check-square");
    pub const CHECK_SQUARE_OFFSET: Self = Self("check-square-offset");
    pub const CHECKERBOARD: Self = Self("checkerboard");
    pub const CHECKS: Self = Self("checks");
    pub const CHEERS: Self = Self("cheers");
    pub const CHEESE: Self = Self("cheese");
    pub const CHEF_HAT: Self = Self("chef-hat");
    pub const CHERRIES: Self = Self("cherries");
    pub const CHURCH: Self = Self("church");
    pub const CIGARETTE: Self = Self("cigarette");
    pub const CIGARETTE_SLASH: Self = Self("cigarette-slash");
    pub const CIRCLE: Self = Self("circle");
    pub const CIRCLE_DASHED: Self = Self("circle-dashed");
    pub const CIRCLE_HALF: Self = Self("circle-half");
    pub const CIRCLE_HALF_TILT: Self = Self("circle-half-tilt");
    pub const CIRCLE_NOTCH: Self = Self("circle-notch");
    pub const CIRCLES_FOUR: Self = Self("circles-four");
    pub const CIRCLES_THREE: Self = Self("circles-three");
    pub const CIRCLES_THREE_PLUS: Self = Self("circles-three-plus");
    pub const CIRCUITRY: Self = Self("circuitry");
    pub const CITY: Self = Self("city");
    pub const CLIPBOARD: Self = Self("clipboard");
    pub const CLIPBOARD_TEXT: Self = Self("clipboard-text");
    pub const CLOCK: Self = Self("clock");
    pub const CLOCK_AFTERNOON: Self = Self("clock-afternoon");
    pub const CLOCK_CLOCKWISE: Self = Self("clock-clockwise");
    pub const CLOCK_COUNTDOWN: Self = Self("clock-countdown");
    pub const CLOCK_COUNTER_CLOCKWISE: Self = Self("clock-counter-clockwise");
    pub const CLOCK_USER: Self = Self("clock-user");
    pub const CLOSED_CAPTIONING: Self = Self("closed-captioning");
    pub const CLOUD: Self = Self("cloud");
    pub const CLOUD_ARROW_DOWN: Self = Self("cloud-arrow-down");
    pub const CLOUD_ARROW_UP: Self = Self("cloud-arrow-up");
    pub const CLOUD_CHECK: Self = Self("cloud-check");
    pub const CLOUD_FOG: Self = Self("cloud-fog");
    pub const CLOUD_LIGHTNING: Self = Self("cloud-lightning");
    pub const CLOUD_MOON: Self = Self("cloud-moon");
    pub const CLOUD_RAIN: Self = Self("cloud-rain");
    pub const CLOUD_SLASH: Self = Self("cloud-slash");
    pub const CLOUD_SNOW: Self = Self("cloud-snow");
    pub const CLOUD_SUN: Self = Self("cloud-sun");
    pub const CLOUD_WARNING: Self = Self("cloud-warning");
    pub const CLOUD_X: Self = Self("cloud-x");
    pub const CLOVER: Self = Self("clover");
    pub const CLUB: Self = Self("club");
    pub const COAT_HANGER: Self = Self("coat-hanger");
    pub const CODE: Self = Self("code");
    pub const CODE_BLOCK: Self = Self("code-block");
    pub const CODE_SIMPLE: Self = Self("code-simple");
    pub const COFFEE: Self = Self("coffee");
    pub const COFFEE_BEAN: Self = Self("coffee-bean");
    pub const COIN: Self = Self("coin");
    pub const COIN_VERTICAL: Self = Self("coin-vertical");
    pub const COINS: Self = Self("coins");
    pub const COLUMNS: Self = Self("columns");
    pub const COLUMNS_PLUS_LEFT: Self = Self("columns-plus-left");
    pub const COLUMNS_PLUS_RIGHT: Self = Self("columns-plus-right");
    pub const COMMAND: Self = Self("command");
    pub const COMPASS: Self = Self("compass");
    pub const COMPASS_ROSE: Self = Self("compass-rose");
    pub const COMPASS_TOOL: Self = Self("compass-tool");
    pub const COMPUTER_TOWER: Self = Self("computer-tower");
    pub const CONFETTI: Self = Self("confetti");
    pub const CONTACTLESS_PAYMENT: Self = Self("contactless-payment");
    pub const CONTROL: Self = Self("control");
    pub const COOKIE: Self = Self("cookie");
    pub const COOKING_POT: Self = Self("cooking-pot");
    pub const COPY: Self = Self("copy");
    pub const COPY_SIMPLE: Self = Self("copy-simple");
    pub const COPYLEFT: Self = Self("copyleft");
    pub const COPYRIGHT: Self = Self("copyright");
    pub const CORNERS_IN: Self = Self("corners-in");
    pub const CORNERS_OUT: Self = Self("corners-out");
    pub const COUCH: Self = Self("couch");
    pub const COURT_BASKETBALL: Self = Self("court-basketball");
    pub const COW: Self = Self("cow");
    pub const COWBOY_HAT: Self = Self("cowboy-hat");
    pub const CPU: Self = Self("cpu");
    pub const CRANE: Self = Self("crane");
    pub const CRANE_TOWER: Self = Self("crane-tower");
    pub const CREDIT_CARD: Self = Self("credit-card");
    pub const CRICKET: Self = Self("cricket");
    pub const CROP: Self = Self("crop");
    pub const CROSS: Self = Self("cross");
    pub const CROSSHAIR: Self = Self("crosshair");
    pub const CROSSHAIR_SIMPLE: Self = Self("crosshair-simple");
    pub const CROWN: Self = Self("crown");
    pub const CROWN_CROSS: Self = Self("crown-cross");
    pub const CROWN_SIMPLE: Self = Self("crown-simple");
    pub const CUBE: Self = Self("cube");
    pub const CUBE_FOCUS: Self = Self("cube-focus");
    pub const CUBE_TRANSPARENT: Self = Self("cube-transparent");
    pub const CURRENCY_BTC: Self = Self("currency-btc");
    pub const CURRENCY_CIRCLE_DOLLAR: Self = Self("currency-circle-dollar");
    pub const CURRENCY_CNY: Self = Self("currency-cny");
    pub const CURRENCY_DOLLAR: Self = Self("currency-dollar");
    pub const CURRENCY_DOLLAR_SIMPLE: Self = Self("currency-dollar-simple");
    pub const CURRENCY_ETH: Self = Self("currency-eth");
    pub const CURRENCY_EUR: Self = Self("currency-eur");
    pub const CURRENCY_GBP: Self = Self("currency-gbp");
    pub const CURRENCY_INR: Self = Self("currency-inr");
    pub const CURRENCY_JPY: Self = Self("currency-jpy");
    pub const CURRENCY_KRW: Self = Self("currency-krw");
    pub const CURRENCY_KZT: Self = Self("currency-kzt");
    pub const CURRENCY_NGN: Self = Self("currency-ngn");
    pub const CURRENCY_RUB: Self = Self("currency-rub");
    pub const CURSOR: Self = Self("cursor");
    pub const CURSOR_CLICK: Self = Self("cursor-click");
    pub const CURSOR_TEXT: Self = Self("cursor-text");
    pub const CYLINDER: Self = Self("cylinder");
    pub const DATABASE: Self = Self("database");
    pub const DESK: Self = Self("desk");
    pub const DESKTOP: Self = Self("desktop");
    pub const DESKTOP_TOWER: Self = Self("desktop-tower");
    pub const DETECTIVE: Self = Self("detective");
    pub const DEVICE_MOBILE: Self = Self("device-mobile");
    pub const DEVICE_MOBILE_CAMERA: Self = Self("device-mobile-camera");
    pub const DEVICE_MOBILE_SLASH: Self = Self("device-mobile-slash");
    pub const DEVICE_MOBILE_SPEAKER: Self = Self("device-mobile-speaker");
    pub const DEVICE_ROTATE: Self = Self("device-rotate");
    pub const DEVICE_TABLET: Self = Self("device-tablet");
    pub const DEVICE_TABLET_CAMERA: Self = Self("device-tablet-camera");
    pub const DEVICE_TABLET_SPEAKER: Self = Self("device-tablet-speaker");
    pub const DEVICES: Self = Self("devices");
    pub const DIAMOND: Self = Self("diamond");
    pub const DIAMONDS_FOUR: Self = Self("diamonds-four");
    pub const DICE_FIVE: Self = Self("dice-five");
    pub const DICE_FOUR: Self = Self("dice-four");
    pub const DICE_ONE: Self = Self("dice-one");
    pub const DICE_SIX: Self = Self("dice-six");
    pub const DICE_THREE: Self = Self("dice-three");
    pub const DICE_TWO: Self = Self("dice-two");
    pub const DISC: Self = Self("disc");
    pub const DISCO_BALL: Self = Self("disco-ball");
    pub const DIVIDE: Self = Self("divide");
    pub const DNA: Self = Self("dna");
    pub const DOG: Self = Self("dog");
    pub const DOOR: Self = Self("door");
    pub const DOOR_OPEN: Self = Self("door-open");
    pub const DOT: Self = Self("dot");
    pub const DOT_OUTLINE: Self = Self("dot-outline");
    pub const DOTS_NINE: Self = Self("dots-nine");
    pub const DOTS_SIX: Self = Self("dots-six");
    pub const DOTS_SIX_VERTICAL: Self = Self("dots-six-vertical");
    pub const DOTS_THREE: Self = Self("dots-three");
    pub const DOTS_THREE_CIRCLE: Self = Self("dots-three-circle");
    pub const DOTS_THREE_CIRCLE_VERTICAL: Self = Self("dots-three-circle-vertical");
    pub const DOTS_THREE_OUTLINE: Self = Self("dots-three-outline");
    pub const DOTS_THREE_OUTLINE_VERTICAL: Self = Self("dots-three-outline-vertical");
    pub const DOTS_THREE_VERTICAL: Self = Self("dots-three-vertical");
    pub const DOWNLOAD: Self = Self("download");
    pub const DOWNLOAD_SIMPLE: Self = Self("download-simple");
    pub const DRESS: Self = Self("dress");
    pub const DRESSER: Self = Self("dresser");
    pub const DRONE: Self = Self("drone");
    pub const DROP: Self = Self("drop");
    pub const DROP_HALF: Self = Self("drop-half");
    pub const DROP_HALF_BOTTOM: Self = Self("drop-half-bottom");
    pub const DROP_SIMPLE: Self = Self("drop-simple");
    pub const DROP_SLASH: Self = Self("drop-slash");
    pub const EAR: Self = Self("ear");
    pub const EAR_SLASH: Self = Self("ear-slash");
    pub const EGG: Self = Self("egg");
    pub const EGG_CRACK: Self = Self("egg-crack");
    pub const EJECT: Self = Self("eject");
    pub const EJECT_SIMPLE: Self = Self("eject-simple");
    pub const ELEVATOR: Self = Self("elevator");
    pub const EMPTY: Self = Self("empty");
    pub const ENGINE: Self = Self("engine");
    pub const ENVELOPE: Self = Self("envelope");
    pub const ENVELOPE_OPEN: Self = Self("envelope-open");
    pub const ENVELOPE_SIMPLE: Self = Self("envelope-simple");
    pub const ENVELOPE_SIMPLE_OPEN: Self = Self("envelope-simple-open");
    pub const EQUALIZER: Self = Self("equalizer");
    pub const EQUALS: Self = Self("equals");
    pub const ERASER: Self = Self("eraser");
    pub const ESCALATOR_DOWN: Self = Self("escalator-down");
    pub const ESCALATOR_UP: Self = Self("escalator-up");
    pub const EXAM: Self = Self("exam");
    pub const EXCLAMATION_MARK: Self = Self("exclamation-mark");
    pub const EXCLUDE: Self = Self("exclude");
    pub const EXCLUDE_SQUARE: Self = Self("exclude-square");
    pub const EXPORT: Self = Self("export");
    pub const EYE: Self = Self("eye");
    pub const EYE_CLOSED: Self = Self("eye-closed");
    pub const EYE_SLASH: Self = Self("eye-slash");
    pub const EYEDROPPER: Self = Self("eyedropper");
    pub const EYEDROPPER_SAMPLE: Self = Self("eyedropper-sample");
    pub const EYEGLASSES: Self = Self("eyeglasses");
    pub const EYES: Self = Self("eyes");
    pub const FACE_MASK: Self = Self("face-mask");
    pub const FACTORY: Self = Self("factory");
    pub const FADERS: Self = Self("faders");
    pub const FADERS_HORIZONTAL: Self = Self("faders-horizontal");
    pub const FALLOUT_SHELTER: Self = Self("fallout-shelter");
    pub const FAN: Self = Self("fan");
    pub const FARM: Self = Self("farm");
    pub const FAST_FORWARD: Self = Self("fast-forward");
    pub const FAST_FORWARD_CIRCLE: Self = Self("fast-forward-circle");
    pub const FEATHER: Self = Self("feather");
    pub const FILE: Self = Self("file");
    pub const FILE_ARCHIVE: Self = Self("file-archive");
    pub const FILE_ARROW_DOWN: Self = Self("file-arrow-down");
    pub const FILE_ARROW_UP: Self = Self("file-arrow-up");
    pub const FILE_AUDIO: Self = Self("file-audio");
    pub const FILE_C: Self = Self("file-c");
    pub const FILE_C_SHARP: Self = Self("file-c-sharp");
    pub const FILE_CLOUD: Self = Self("file-cloud");
    pub const FILE_CODE: Self = Self("file-code");
    pub const FILE_CPP: Self = Self("file-cpp");
    pub const FILE_CSS: Self = Self("file-css");
    pub const FILE_CSV: Self = Self("file-csv");
    pub const FILE_DASHED: Self = Self("file-dashed");
    pub const FILE_DOC: Self = Self("file-doc");
    pub const FILE_HTML: Self = Self("file-html");
    pub const FILE_IMAGE: Self = Self("file-image");
    pub const FILE_INI: Self = Self("file-ini");
    pub const FILE_JPG: Self = Self("file-jpg");
    pub const FILE_JS: Self = Self("file-js");
    pub const FILE_JSX: Self = Self("file-jsx");
    pub const FILE_LOCK: Self = Self("file-lock");
    pub const FILE_MAGNIFYING_GLASS: Self = Self("file-magnifying-glass");
    pub const FILE_MD: Self = Self("file-md");
    pub const FILE_MINUS: Self = Self("file-minus");
    pub const FILE_PDF: Self = Self("file-pdf");
    pub const FILE_PLUS: Self = Self("file-plus");
    pub const FILE_PNG: Self = Self("file-png");
    pub const FILE_PPT: Self = Self("file-ppt");
    pub const FILE_PY: Self = Self("file-py");
    pub const FILE_RS: Self = Self("file-rs");
    pub const FILE_SQL: Self = Self("file-sql");
    pub const FILE_SVG: Self = Self("file-svg");
    pub const FILE_TEXT: Self = Self("file-text");
    pub const FILE_TS: Self = Self("file-ts");
    pub const FILE_TSX: Self = Self("file-tsx");
    pub const FILE_TXT: Self = Self("file-txt");
    pub const FILE_VIDEO: Self = Self("file-video");
    pub const FILE_VUE: Self = Self("file-vue");
    pub const FILE_X: Self = Self("file-x");
    pub const FILE_XLS: Self = Self("file-xls");
    pub const FILE_ZIP: Self = Self("file-zip");
    pub const FILES: Self = Self("files");
    pub const FILM_REEL: Self = Self("film-reel");
    pub const FILM_SCRIPT: Self = Self("film-script");
    pub const FILM_SLATE: Self = Self("film-slate");
    pub const FILM_STRIP: Self = Self("film-strip");
    pub const FINGERPRINT: Self = Self("fingerprint");
    pub const FINGERPRINT_SIMPLE: Self = Self("fingerprint-simple");
    pub const FINN_THE_HUMAN: Self = Self("finn-the-human");
    pub const FIRE: Self = Self("fire");
    pub const FIRE_EXTINGUISHER: Self = Self("fire-extinguisher");
    pub const FIRE_SIMPLE: Self = Self("fire-simple");
    pub const FIRE_TRUCK: Self = Self("fire-truck");
    pub const FIRST_AID: Self = Self("first-aid");
    pub const FIRST_AID_KIT: Self = Self("first-aid-kit");
    pub const FISH: Self = Self("fish");
    pub const FISH_SIMPLE: Self = Self("fish-simple");
    pub const FLAG: Self = Self("flag");
    pub const FLAG_BANNER: Self = Self("flag-banner");
    pub const FLAG_BANNER_FOLD: Self = Self("flag-banner-fold");
    pub const FLAG_CHECKERED: Self = Self("flag-checkered");
    pub const FLAG_PENNANT: Self = Self("flag-pennant");
    pub const FLAME: Self = Self("flame");
    pub const FLASHLIGHT: Self = Self("flashlight");
    pub const FLASK: Self = Self("flask");
    pub const FLIP_HORIZONTAL: Self = Self("flip-horizontal");
    pub const FLIP_VERTICAL: Self = Self("flip-vertical");
    pub const FLOPPY_DISK: Self = Self("floppy-disk");
    pub const FLOPPY_DISK_BACK: Self = Self("floppy-disk-back");
    pub const FLOW_ARROW: Self = Self("flow-arrow");
    pub const FLOWER: Self = Self("flower");
    pub const FLOWER_LOTUS: Self = Self("flower-lotus");
    pub const FLOWER_TULIP: Self = Self("flower-tulip");
    pub const FLYING_SAUCER: Self = Self("flying-saucer");
    pub const FOLDER: Self = Self("folder");
    pub const FOLDER_DASHED: Self = Self("folder-dashed");
    pub const FOLDER_LOCK: Self = Self("folder-lock");
    pub const FOLDER_MINUS: Self = Self("folder-minus");
    pub const FOLDER_OPEN: Self = Self("folder-open");
    pub const FOLDER_PLUS: Self = Self("folder-plus");
    pub const FOLDER_SIMPLE: Self = Self("folder-simple");
    pub const FOLDER_SIMPLE_DASHED: Self = Self("folder-simple-dashed");
    pub const FOLDER_SIMPLE_LOCK: Self = Self("folder-simple-lock");
    pub const FOLDER_SIMPLE_MINUS: Self = Self("folder-simple-minus");
    pub const FOLDER_SIMPLE_PLUS: Self = Self("folder-simple-plus");
    pub const FOLDER_SIMPLE_STAR: Self = Self("folder-simple-star");
    pub const FOLDER_SIMPLE_USER: Self = Self("folder-simple-user");
    pub const FOLDER_STAR: Self = Self("folder-star");
    pub const FOLDER_USER: Self = Self("folder-user");
    pub const FOLDERS: Self = Self("folders");
    pub const FOOTBALL: Self = Self("football");
    pub const FOOTBALL_HELMET: Self = Self("football-helmet");
    pub const FOOTPRINTS: Self = Self("footprints");
    pub const FORK_KNIFE: Self = Self("fork-knife");
    pub const FOUR_K: Self = Self("four-k");
    pub const FRAME_CORNERS: Self = Self("frame-corners");
    pub const FUNCTION: Self = Self("function");
    pub const FUNNEL: Self = Self("funnel");
    pub const FUNNEL_SIMPLE: Self = Self("funnel-simple");
    pub const FUNNEL_SIMPLE_X: Self = Self("funnel-simple-x");
    pub const FUNNEL_X: Self = Self("funnel-x");
    pub const GAME_CONTROLLER: Self = Self("game-controller");
    pub const GARAGE: Self = Self("garage");
    pub const GAS_CAN: Self = Self("gas-can");
    pub const GAS_PUMP: Self = Self("gas-pump");
    pub const GAUGE: Self = Self("gauge");
    pub const GAVEL: Self = Self("gavel");
    pub const GEAR: Self = Self("gear");
    pub const GEAR_FINE: Self = Self("gear-fine");
    pub const GEAR_SIX: Self = Self("gear-six");
    pub const GENDER_FEMALE: Self = Self("gender-female");
    pub const GENDER_INTERSEX: Self = Self("gender-intersex");
    pub const GENDER_MALE: Self = Self("gender-male");
    pub const GENDER_NEUTER: Self = Self("gender-neuter");
    pub const GENDER_NONBINARY: Self = Self("gender-nonbinary");
    pub const GENDER_TRANSGENDER: Self = Self("gender-transgender");
    pub const GHOST: Self = Self("ghost");
    pub const GIF: Self = Self("gif");
    pub const GIFT: Self = Self("gift");
    pub const GIT_BRANCH: Self = Self("git-branch");
    pub const GIT_COMMIT: Self = Self("git-commit");
    pub const GIT_DIFF: Self = Self("git-diff");
    pub const GIT_FORK: Self = Self("git-fork");
    pub const GIT_MERGE: Self = Self("git-merge");
    pub const GIT_PULL_REQUEST: Self = Self("git-pull-request");
    pub const GITHUB_ACCESSIBILITY: Self = Self("github-accessibility");
    pub const GITHUB_ACCESSIBILITY_INSET: Self = Self("github-accessibility-inset");
    pub const GITHUB_AGENT: Self = Self("github-agent");
    pub const GITHUB_AI_MODEL: Self = Self("github-ai-model");
    pub const GITHUB_ALERT: Self = Self("github-alert");
    pub const GITHUB_APPS: Self = Self("github-apps");
    pub const GITHUB_ARCHIVE: Self = Self("github-archive");
    pub const GITHUB_ARROW_BOTH: Self = Self("github-arrow-both");
    pub const GITHUB_ARROW_DOWN: Self = Self("github-arrow-down");
    pub const GITHUB_ARROW_DOWN_LEFT: Self = Self("github-arrow-down-left");
    pub const GITHUB_ARROW_DOWN_RIGHT: Self = Self("github-arrow-down-right");
    pub const GITHUB_ARROW_LEFT: Self = Self("github-arrow-left");
    pub const GITHUB_ARROW_RIGHT: Self = Self("github-arrow-right");
    pub const GITHUB_ARROW_SWITCH: Self = Self("github-arrow-switch");
    pub const GITHUB_ARROW_UP: Self = Self("github-arrow-up");
    pub const GITHUB_ARROW_UP_LEFT: Self = Self("github-arrow-up-left");
    pub const GITHUB_ARROW_UP_RIGHT: Self = Self("github-arrow-up-right");
    pub const GITHUB_BEAKER: Self = Self("github-beaker");
    pub const GITHUB_BELL: Self = Self("github-bell");
    pub const GITHUB_BELL_SLASH: Self = Self("github-bell-slash");
    pub const GITHUB_BLOCKED: Self = Self("github-blocked");
    pub const GITHUB_BOLD: Self = Self("github-bold");
    pub const GITHUB_BOOK: Self = Self("github-book");
    pub const GITHUB_BOOK_LOCKED: Self = Self("github-book-locked");
    pub const GITHUB_BOOKMARK: Self = Self("github-bookmark");
    pub const GITHUB_BOOKMARK_SLASH: Self = Self("github-bookmark-slash");
    pub const GITHUB_BOOLEAN_OFF: Self = Self("github-boolean-off");
    pub const GITHUB_BOOLEAN_ON: Self = Self("github-boolean-on");
    pub const GITHUB_BRIEFCASE: Self = Self("github-briefcase");
    pub const GITHUB_BROADCAST: Self = Self("github-broadcast");
    pub const GITHUB_BROWSER: Self = Self("github-browser");
    pub const GITHUB_BUG: Self = Self("github-bug");
    pub const GITHUB_CACHE: Self = Self("github-cache");
    pub const GITHUB_CALENDAR: Self = Self("github-calendar");
    pub const GITHUB_CHAT: Self = Self("github-chat");
    pub const GITHUB_CHAT_ADD: Self = Self("github-chat-add");
    pub const GITHUB_CHAT_LOCKED: Self = Self("github-chat-locked");
    pub const GITHUB_CHAT_QUESTION: Self = Self("github-chat-question");
    pub const GITHUB_CHECK: Self = Self("github-check");
    pub const GITHUB_CHECK_AGENT: Self = Self("github-check-agent");
    pub const GITHUB_CHECK_CIRCLE: Self = Self("github-check-circle");
    pub const GITHUB_CHECKBOX: Self = Self("github-checkbox");
    pub const GITHUB_CHECKLIST: Self = Self("github-checklist");
    pub const GITHUB_CHEVRON_DOWN: Self = Self("github-chevron-down");
    pub const GITHUB_CHEVRON_LEFT: Self = Self("github-chevron-left");
    pub const GITHUB_CHEVRON_RIGHT: Self = Self("github-chevron-right");
    pub const GITHUB_CHEVRON_UP: Self = Self("github-chevron-up");
    pub const GITHUB_CIRCLE: Self = Self("github-circle");
    pub const GITHUB_CIRCLE_SLASH: Self = Self("github-circle-slash");
    pub const GITHUB_CLOCK: Self = Self("github-clock");
    pub const GITHUB_CLOUD: Self = Self("github-cloud");
    pub const GITHUB_CLOUD_OFFLINE: Self = Self("github-cloud-offline");
    pub const GITHUB_CODE: Self = Self("github-code");
    pub const GITHUB_CODE_BADGE: Self = Self("github-code-badge");
    pub const GITHUB_CODE_OF_CONDUCT: Self = Self("github-code-of-conduct");
    pub const GITHUB_CODE_REVIEW: Self = Self("github-code-review");
    pub const GITHUB_CODE_SQUARE: Self = Self("github-code-square");
    pub const GITHUB_CODESCAN: Self = Self("github-codescan");
    pub const GITHUB_CODESCAN_CHECKMARK: Self = Self("github-codescan-checkmark");
    pub const GITHUB_CODESPACES: Self = Self("github-codespaces");
    pub const GITHUB_COLUMNS: Self = Self("github-columns");
    pub const GITHUB_COMMAND_PALETTE: Self = Self("github-command-palette");
    pub const GITHUB_COMMENT: Self = Self("github-comment");
    pub const GITHUB_COMMENT_AI: Self = Self("github-comment-ai");
    pub const GITHUB_COMMENT_DISCUSSION: Self = Self("github-comment-discussion");
    pub const GITHUB_COMMENT_LOCKED: Self = Self("github-comment-locked");
    pub const GITHUB_COMPOSE: Self = Self("github-compose");
    pub const GITHUB_CONTAINER: Self = Self("github-container");
    pub const GITHUB_COPY: Self = Self("github-copy");
    pub const GITHUB_CPU: Self = Self("github-cpu");
    pub const GITHUB_CREDIT_CARD: Self = Self("github-credit-card");
    pub const GITHUB_CROSS_REFERENCE: Self = Self("github-cross-reference");
    pub const GITHUB_CROSSHAIRS: Self = Self("github-crosshairs");
    pub const GITHUB_CURSOR: Self = Self("github-cursor");
    pub const GITHUB_DASH: Self = Self("github-dash");
    pub const GITHUB_DASHBOARD: Self = Self("github-dashboard");
    pub const GITHUB_DATABASE: Self = Self("github-database");
    pub const GITHUB_DEPENDABOT: Self = Self("github-dependabot");
    pub const GITHUB_DESKTOP_DOWNLOAD: Self = Self("github-desktop-download");
    pub const GITHUB_DEVICE_CAMERA: Self = Self("github-device-camera");
    pub const GITHUB_DEVICE_CAMERA_VIDEO: Self = Self("github-device-camera-video");
    pub const GITHUB_DEVICE_DESKTOP: Self = Self("github-device-desktop");
    pub const GITHUB_DEVICE_MOBILE: Self = Self("github-device-mobile");
    pub const GITHUB_DEVICES: Self = Self("github-devices");
    pub const GITHUB_DIAMOND: Self = Self("github-diamond");
    pub const GITHUB_DICE: Self = Self("github-dice");
    pub const GITHUB_DIFF: Self = Self("github-diff");
    pub const GITHUB_DIFF_ADDED: Self = Self("github-diff-added");
    pub const GITHUB_DIFF_IGNORED: Self = Self("github-diff-ignored");
    pub const GITHUB_DIFF_MODIFIED: Self = Self("github-diff-modified");
    pub const GITHUB_DIFF_REMOVED: Self = Self("github-diff-removed");
    pub const GITHUB_DIFF_RENAMED: Self = Self("github-diff-renamed");
    pub const GITHUB_DISCUSSION_CLOSED: Self = Self("github-discussion-closed");
    pub const GITHUB_DISCUSSION_DUPLICATE: Self = Self("github-discussion-duplicate");
    pub const GITHUB_DISCUSSION_OUTDATED: Self = Self("github-discussion-outdated");
    pub const GITHUB_DOT: Self = Self("github-dot");
    pub const GITHUB_DOWNLOAD: Self = Self("github-download");
    pub const GITHUB_DUPLICATE: Self = Self("github-duplicate");
    pub const GITHUB_ELLIPSIS: Self = Self("github-ellipsis");
    pub const GITHUB_EXCLAMATION: Self = Self("github-exclamation");
    pub const GITHUB_EYE: Self = Self("github-eye");
    pub const GITHUB_EYE_CLOSED: Self = Self("github-eye-closed");
    pub const GITHUB_FEED_DISCUSSION: Self = Self("github-feed-discussion");
    pub const GITHUB_FEED_FORKED: Self = Self("github-feed-forked");
    pub const GITHUB_FEED_HEART: Self = Self("github-feed-heart");
    pub const GITHUB_FEED_ISSUE_CLOSED: Self = Self("github-feed-issue-closed");
    pub const GITHUB_FEED_ISSUE_DRAFT: Self = Self("github-feed-issue-draft");
    pub const GITHUB_FEED_ISSUE_OPEN: Self = Self("github-feed-issue-open");
    pub const GITHUB_FEED_ISSUE_REOPEN: Self = Self("github-feed-issue-reopen");
    pub const GITHUB_FEED_MERGED: Self = Self("github-feed-merged");
    pub const GITHUB_FEED_PERSON: Self = Self("github-feed-person");
    pub const GITHUB_FEED_PLUS: Self = Self("github-feed-plus");
    pub const GITHUB_FEED_PUBLIC: Self = Self("github-feed-public");
    pub const GITHUB_FEED_PULL_REQUEST_CLOSED: Self = Self("github-feed-pull-request-closed");
    pub const GITHUB_FEED_PULL_REQUEST_DRAFT: Self = Self("github-feed-pull-request-draft");
    pub const GITHUB_FEED_PULL_REQUEST_OPEN: Self = Self("github-feed-pull-request-open");
    pub const GITHUB_FEED_REPO: Self = Self("github-feed-repo");
    pub const GITHUB_FEED_ROCKET: Self = Self("github-feed-rocket");
    pub const GITHUB_FEED_STAR: Self = Self("github-feed-star");
    pub const GITHUB_FEED_TAG: Self = Self("github-feed-tag");
    pub const GITHUB_FEED_TROPHY: Self = Self("github-feed-trophy");
    pub const GITHUB_FILE: Self = Self("github-file");
    pub const GITHUB_FILE_ADDED: Self = Self("github-file-added");
    pub const GITHUB_FILE_BADGE: Self = Self("github-file-badge");
    pub const GITHUB_FILE_BINARY: Self = Self("github-file-binary");
    pub const GITHUB_FILE_CHECK: Self = Self("github-file-check");
    pub const GITHUB_FILE_CODE: Self = Self("github-file-code");
    pub const GITHUB_FILE_DIFF: Self = Self("github-file-diff");
    pub const GITHUB_FILE_DIRECTORY: Self = Self("github-file-directory");
    pub const GITHUB_FILE_DIRECTORY_OPEN_FILL: Self = Self("github-file-directory-open-fill");
    pub const GITHUB_FILE_DIRECTORY_SYMLINK: Self = Self("github-file-directory-symlink");
    pub const GITHUB_FILE_MEDIA: Self = Self("github-file-media");
    pub const GITHUB_FILE_MOVED: Self = Self("github-file-moved");
    pub const GITHUB_FILE_REMOVED: Self = Self("github-file-removed");
    pub const GITHUB_FILE_SUBMODULE: Self = Self("github-file-submodule");
    pub const GITHUB_FILE_SYMLINK_FILE: Self = Self("github-file-symlink-file");
    pub const GITHUB_FILE_ZIP: Self = Self("github-file-zip");
    pub const GITHUB_FILTER: Self = Self("github-filter");
    pub const GITHUB_FILTER_REMOVE: Self = Self("github-filter-remove");
    pub const GITHUB_FISCAL_HOST: Self = Self("github-fiscal-host");
    pub const GITHUB_FLAG: Self = Self("github-flag");
    pub const GITHUB_FLAME: Self = Self("github-flame");
    pub const GITHUB_FLOWCHART: Self = Self("github-flowchart");
    pub const GITHUB_FOCUS_CENTER: Self = Self("github-focus-center");
    pub const GITHUB_FOLD: Self = Self("github-fold");
    pub const GITHUB_FOLD_DOWN: Self = Self("github-fold-down");
    pub const GITHUB_FOLD_UP: Self = Self("github-fold-up");
    pub const GITHUB_GEAR: Self = Self("github-gear");
    pub const GITHUB_GIFT: Self = Self("github-gift");
    pub const GITHUB_GIT_BRANCH: Self = Self("github-git-branch");
    pub const GITHUB_GIT_BRANCH_CHECK: Self = Self("github-git-branch-check");
    pub const GITHUB_GIT_CLOSED_AGENT: Self = Self("github-git-closed-agent");
    pub const GITHUB_GIT_COMMIT: Self = Self("github-git-commit");
    pub const GITHUB_GIT_COMPARE: Self = Self("github-git-compare");
    pub const GITHUB_GIT_DRAFT_AGENT: Self = Self("github-git-draft-agent");
    pub const GITHUB_GIT_MERGE: Self = Self("github-git-merge");
    pub const GITHUB_GIT_MERGE_AGENT: Self = Self("github-git-merge-agent");
    pub const GITHUB_GIT_MERGE_QUEUE: Self = Self("github-git-merge-queue");
    pub const GITHUB_GIT_PULL_REQUEST: Self = Self("github-git-pull-request");
    pub const GITHUB_GIT_PULL_REQUEST_AGENT: Self = Self("github-git-pull-request-agent");
    pub const GITHUB_GIT_PULL_REQUEST_CLOSED: Self = Self("github-git-pull-request-closed");
    pub const GITHUB_GIT_PULL_REQUEST_DRAFT: Self = Self("github-git-pull-request-draft");
    pub const GITHUB_GIT_PULL_REQUEST_LOCKED: Self = Self("github-git-pull-request-locked");
    pub const GITHUB_GIT_PULL_REQUEST_UNLISTED: Self = Self("github-git-pull-request-unlisted");
    pub const GITHUB_GIT_QUE_MERGE_AGENT: Self = Self("github-git-que-merge-agent");
    pub const GITHUB_GLOBE: Self = Self("github-globe");
    pub const GITHUB_GOAL: Self = Self("github-goal");
    pub const GITHUB_GRABBER: Self = Self("github-grabber");
    pub const GITHUB_GRAPH: Self = Self("github-graph");
    pub const GITHUB_GRAPH_BAR_HORIZONTAL: Self = Self("github-graph-bar-horizontal");
    pub const GITHUB_GRAPH_BAR_VERTICAL: Self = Self("github-graph-bar-vertical");
    pub const GITHUB_GRAPH_STACKED_AREA: Self = Self("github-graph-stacked-area");
    pub const GITHUB_HASH: Self = Self("github-hash");
    pub const GITHUB_HEADING: Self = Self("github-heading");
    pub const GITHUB_HEART: Self = Self("github-heart");
    pub const GITHUB_HISTORY: Self = Self("github-history");
    pub const GITHUB_HOME: Self = Self("github-home");
    pub const GITHUB_HORIZONTAL_RULE: Self = Self("github-horizontal-rule");
    pub const GITHUB_HOURGLASS: Self = Self("github-hourglass");
    pub const GITHUB_HUBOT: Self = Self("github-hubot");
    pub const GITHUB_ID_BADGE: Self = Self("github-id-badge");
    pub const GITHUB_IMAGE: Self = Self("github-image");
    pub const GITHUB_INBOX: Self = Self("github-inbox");
    pub const GITHUB_INFINITY: Self = Self("github-infinity");
    pub const GITHUB_INFO: Self = Self("github-info");
    pub const GITHUB_ISSUE_CLOSED: Self = Self("github-issue-closed");
    pub const GITHUB_ISSUE_DRAFT: Self = Self("github-issue-draft");
    pub const GITHUB_ISSUE_LOCKED: Self = Self("github-issue-locked");
    pub const GITHUB_ISSUE_OPENED: Self = Self("github-issue-opened");
    pub const GITHUB_ISSUE_RELATES_TO: Self = Self("github-issue-relates-to");
    pub const GITHUB_ISSUE_REOPENED: Self = Self("github-issue-reopened");
    pub const GITHUB_ISSUE_TRACKED_BY: Self = Self("github-issue-tracked-by");
    pub const GITHUB_ISSUE_TRACKS: Self = Self("github-issue-tracks");
    pub const GITHUB_ITALIC: Self = Self("github-italic");
    pub const GITHUB_ITERATIONS: Self = Self("github-iterations");
    pub const GITHUB_KEBAB_HORIZONTAL: Self = Self("github-kebab-horizontal");
    pub const GITHUB_KEY: Self = Self("github-key");
    pub const GITHUB_KEY_ASTERISK: Self = Self("github-key-asterisk");
    pub const GITHUB_LAW: Self = Self("github-law");
    pub const GITHUB_LIBRARY: Self = Self("github-library");
    pub const GITHUB_LIGHT_BULB: Self = Self("github-light-bulb");
    pub const GITHUB_LINK: Self = Self("github-link");
    pub const GITHUB_LINK_EXTERNAL: Self = Self("github-link-external");
    pub const GITHUB_LIST_ORDERED: Self = Self("github-list-ordered");
    pub const GITHUB_LIST_UNORDERED: Self = Self("github-list-unordered");
    pub const GITHUB_LOCATION: Self = Self("github-location");
    pub const GITHUB_LOCK: Self = Self("github-lock");
    pub const GITHUB_LOG: Self = Self("github-log");
    pub const GITHUB_LOOP: Self = Self("github-loop");
    pub const GITHUB_MAIL: Self = Self("github-mail");
    pub const GITHUB_MARK: Self = Self("github-mark");
    pub const GITHUB_MARKDOWN: Self = Self("github-markdown");
    pub const GITHUB_MAXIMIZE: Self = Self("github-maximize");
    pub const GITHUB_MCP: Self = Self("github-mcp");
    pub const GITHUB_MEGAPHONE: Self = Self("github-megaphone");
    pub const GITHUB_MENTION: Self = Self("github-mention");
    pub const GITHUB_METER: Self = Self("github-meter");
    pub const GITHUB_MILESTONE: Self = Self("github-milestone");
    pub const GITHUB_MINIMIZE: Self = Self("github-minimize");
    pub const GITHUB_MIRROR: Self = Self("github-mirror");
    pub const GITHUB_MOON: Self = Self("github-moon");
    pub const GITHUB_MORTAR_BOARD: Self = Self("github-mortar-board");
    pub const GITHUB_MOVE_TO_BOTTOM: Self = Self("github-move-to-bottom");
    pub const GITHUB_MOVE_TO_END: Self = Self("github-move-to-end");
    pub const GITHUB_MOVE_TO_START: Self = Self("github-move-to-start");
    pub const GITHUB_MOVE_TO_TOP: Self = Self("github-move-to-top");
    pub const GITHUB_MULTI_SELECT: Self = Self("github-multi-select");
    pub const GITHUB_MUTE: Self = Self("github-mute");
    pub const GITHUB_NO_ENTRY: Self = Self("github-no-entry");
    pub const GITHUB_NODE: Self = Self("github-node");
    pub const GITHUB_NORTH_STAR: Self = Self("github-north-star");
    pub const GITHUB_NOTE: Self = Self("github-note");
    pub const GITHUB_NUMBER: Self = Self("github-number");
    pub const GITHUB_ORGANIZATION: Self = Self("github-organization");
    pub const GITHUB_PACKAGE: Self = Self("github-package");
    pub const GITHUB_PACKAGE_DEPENDENCIES: Self = Self("github-package-dependencies");
    pub const GITHUB_PACKAGE_DEPENDENTS: Self = Self("github-package-dependents");
    pub const GITHUB_PAINTBRUSH: Self = Self("github-paintbrush");
    pub const GITHUB_PAPER_AIRPLANE: Self = Self("github-paper-airplane");
    pub const GITHUB_PAPERCLIP: Self = Self("github-paperclip");
    pub const GITHUB_PASSKEY_FILL: Self = Self("github-passkey-fill");
    pub const GITHUB_PASTE: Self = Self("github-paste");
    pub const GITHUB_PAUSE: Self = Self("github-pause");
    pub const GITHUB_PENCIL: Self = Self("github-pencil");
    pub const GITHUB_PENCIL_AI: Self = Self("github-pencil-ai");
    pub const GITHUB_PEOPLE: Self = Self("github-people");
    pub const GITHUB_PERSON: Self = Self("github-person");
    pub const GITHUB_PERSON_ADD: Self = Self("github-person-add");
    pub const GITHUB_PERSON_CURSOR: Self = Self("github-person-cursor");
    pub const GITHUB_PIN: Self = Self("github-pin");
    pub const GITHUB_PIN_SLASH: Self = Self("github-pin-slash");
    pub const GITHUB_PIVOT_COLUMN: Self = Self("github-pivot-column");
    pub const GITHUB_PLAY: Self = Self("github-play");
    pub const GITHUB_PLUG: Self = Self("github-plug");
    pub const GITHUB_PLUS: Self = Self("github-plus");
    pub const GITHUB_PLUS_CIRCLE: Self = Self("github-plus-circle");
    pub const GITHUB_PROJECT: Self = Self("github-project");
    pub const GITHUB_PROJECT_CHECK: Self = Self("github-project-check");
    pub const GITHUB_PROJECT_ROADMAP: Self = Self("github-project-roadmap");
    pub const GITHUB_PROJECT_SYMLINK: Self = Self("github-project-symlink");
    pub const GITHUB_PROJECT_TEMPLATE: Self = Self("github-project-template");
    pub const GITHUB_PULSE: Self = Self("github-pulse");
    pub const GITHUB_QUESTION: Self = Self("github-question");
    pub const GITHUB_QUESTION_BUBBLE: Self = Self("github-question-bubble");
    pub const GITHUB_QUOTE: Self = Self("github-quote");
    pub const GITHUB_READ: Self = Self("github-read");
    pub const GITHUB_REDO: Self = Self("github-redo");
    pub const GITHUB_REL_FILE_PATH: Self = Self("github-rel-file-path");
    pub const GITHUB_RELEASE: Self = Self("github-release");
    pub const GITHUB_REPLY: Self = Self("github-reply");
    pub const GITHUB_REPO: Self = Self("github-repo");
    pub const GITHUB_REPO_CLONE: Self = Self("github-repo-clone");
    pub const GITHUB_REPO_DELETE: Self = Self("github-repo-delete");
    pub const GITHUB_REPO_DELETED: Self = Self("github-repo-deleted");
    pub const GITHUB_REPO_FORKED: Self = Self("github-repo-forked");
    pub const GITHUB_REPO_FORKED_LOCKED: Self = Self("github-repo-forked-locked");
    pub const GITHUB_REPO_LOCKED: Self = Self("github-repo-locked");
    pub const GITHUB_REPO_PULL: Self = Self("github-repo-pull");
    pub const GITHUB_REPO_PUSH: Self = Self("github-repo-push");
    pub const GITHUB_REPO_TEMPLATE: Self = Self("github-repo-template");
    pub const GITHUB_REPORT: Self = Self("github-report");
    pub const GITHUB_ROCKET: Self = Self("github-rocket");
    pub const GITHUB_ROWS: Self = Self("github-rows");
    pub const GITHUB_RSS: Self = Self("github-rss");
    pub const GITHUB_RUBY: Self = Self("github-ruby");
    pub const GITHUB_SANDBOX: Self = Self("github-sandbox");
    pub const GITHUB_SCREEN_FULL: Self = Self("github-screen-full");
    pub const GITHUB_SCREEN_NORMAL: Self = Self("github-screen-normal");
    pub const GITHUB_SEARCH: Self = Self("github-search");
    pub const GITHUB_SERVER: Self = Self("github-server");
    pub const GITHUB_SHARE: Self = Self("github-share");
    pub const GITHUB_SHARE_ANDROID: Self = Self("github-share-android");
    pub const GITHUB_SHIELD: Self = Self("github-shield");
    pub const GITHUB_SHIELD_CHECK: Self = Self("github-shield-check");
    pub const GITHUB_SHIELD_LOCK: Self = Self("github-shield-lock");
    pub const GITHUB_SHIELD_SLASH: Self = Self("github-shield-slash");
    pub const GITHUB_SHIELD_X: Self = Self("github-shield-x");
    pub const GITHUB_SIDEBAR_COLLAPSE: Self = Self("github-sidebar-collapse");
    pub const GITHUB_SIDEBAR_EXPAND: Self = Self("github-sidebar-expand");
    pub const GITHUB_SIGN_IN: Self = Self("github-sign-in");
    pub const GITHUB_SIGN_OUT: Self = Self("github-sign-out");
    pub const GITHUB_SINGLE_SELECT: Self = Self("github-single-select");
    pub const GITHUB_SKIP: Self = Self("github-skip");
    pub const GITHUB_SLIDERS: Self = Self("github-sliders");
    pub const GITHUB_SMILEY: Self = Self("github-smiley");
    pub const GITHUB_SMILEY_FROWN: Self = Self("github-smiley-frown");
    pub const GITHUB_SMILEY_FRUSTRATED: Self = Self("github-smiley-frustrated");
    pub const GITHUB_SMILEY_GRIN: Self = Self("github-smiley-grin");
    pub const GITHUB_SMILEY_NEUTRAL: Self = Self("github-smiley-neutral");
    pub const GITHUB_SORT_ASC: Self = Self("github-sort-asc");
    pub const GITHUB_SORT_DESC: Self = Self("github-sort-desc");
    pub const GITHUB_SPACE: Self = Self("github-space");
    pub const GITHUB_SPACING_LARGE: Self = Self("github-spacing-large");
    pub const GITHUB_SPACING_MEDIUM: Self = Self("github-spacing-medium");
    pub const GITHUB_SPACING_SMALL: Self = Self("github-spacing-small");
    pub const GITHUB_SPARKLE: Self = Self("github-sparkle");
    pub const GITHUB_SPARKLES_FILL: Self = Self("github-sparkles-fill");
    pub const GITHUB_SPLIT_VIEW: Self = Self("github-split-view");
    pub const GITHUB_SPONSOR_TIERS: Self = Self("github-sponsor-tiers");
    pub const GITHUB_SQUARE: Self = Self("github-square");
    pub const GITHUB_SQUARE_CIRCLE: Self = Self("github-square-circle");
    pub const GITHUB_SQUIRREL: Self = Self("github-squirrel");
    pub const GITHUB_STACK: Self = Self("github-stack");
    pub const GITHUB_STACK_ADD: Self = Self("github-stack-add");
    pub const GITHUB_STACK_CHECK: Self = Self("github-stack-check");
    pub const GITHUB_STACK_REMOVE: Self = Self("github-stack-remove");
    pub const GITHUB_STACK_SLASH: Self = Self("github-stack-slash");
    pub const GITHUB_STAR: Self = Self("github-star");
    pub const GITHUB_STOP: Self = Self("github-stop");
    pub const GITHUB_STOPWATCH: Self = Self("github-stopwatch");
    pub const GITHUB_STRIKETHROUGH: Self = Self("github-strikethrough");
    pub const GITHUB_SUN: Self = Self("github-sun");
    pub const GITHUB_SYNC: Self = Self("github-sync");
    pub const GITHUB_TAB: Self = Self("github-tab");
    pub const GITHUB_TAB_EXTERNAL: Self = Self("github-tab-external");
    pub const GITHUB_TABLE: Self = Self("github-table");
    pub const GITHUB_TAG: Self = Self("github-tag");
    pub const GITHUB_TASKLIST: Self = Self("github-tasklist");
    pub const GITHUB_TELESCOPE: Self = Self("github-telescope");
    pub const GITHUB_TERMINAL: Self = Self("github-terminal");
    pub const GITHUB_TERMINAL_LOCKED: Self = Self("github-terminal-locked");
    pub const GITHUB_THREE_BARS: Self = Self("github-three-bars");
    pub const GITHUB_THUMBSDOWN: Self = Self("github-thumbsdown");
    pub const GITHUB_THUMBSUP: Self = Self("github-thumbsup");
    pub const GITHUB_TOOLS: Self = Self("github-tools");
    pub const GITHUB_TRACKED_BY_CLOSED_COMPLETED: Self = Self("github-tracked-by-closed-completed");
    pub const GITHUB_TRACKED_BY_CLOSED_NOT_PLANNED: Self =
        Self("github-tracked-by-closed-not-planned");
    pub const GITHUB_TRASH: Self = Self("github-trash");
    pub const GITHUB_TRIANGLE: Self = Self("github-triangle");
    pub const GITHUB_TRIANGLE_CIRCLE: Self = Self("github-triangle-circle");
    pub const GITHUB_TRIANGLE_DOWN: Self = Self("github-triangle-down");
    pub const GITHUB_TRIANGLE_LEFT: Self = Self("github-triangle-left");
    pub const GITHUB_TRIANGLE_RIGHT: Self = Self("github-triangle-right");
    pub const GITHUB_TRIANGLE_UP: Self = Self("github-triangle-up");
    pub const GITHUB_TROPHY: Self = Self("github-trophy");
    pub const GITHUB_TYPOGRAPHY: Self = Self("github-typography");
    pub const GITHUB_UNDO: Self = Self("github-undo");
    pub const GITHUB_UNFOLD: Self = Self("github-unfold");
    pub const GITHUB_UNLINK: Self = Self("github-unlink");
    pub const GITHUB_UNLOCK: Self = Self("github-unlock");
    pub const GITHUB_UNMUTE: Self = Self("github-unmute");
    pub const GITHUB_UNREAD: Self = Self("github-unread");
    pub const GITHUB_UNVERIFIED: Self = Self("github-unverified");
    pub const GITHUB_UNWRAP: Self = Self("github-unwrap");
    pub const GITHUB_UPLOAD: Self = Self("github-upload");
    pub const GITHUB_VERIFIED: Self = Self("github-verified");
    pub const GITHUB_VERSIONS: Self = Self("github-versions");
    pub const GITHUB_VIDEO: Self = Self("github-video");
    pub const GITHUB_VIEW_FILES: Self = Self("github-view-files");
    pub const GITHUB_VSCODE: Self = Self("github-vscode");
    pub const GITHUB_WALL: Self = Self("github-wall");
    pub const GITHUB_WEBHOOK: Self = Self("github-webhook");
    pub const GITHUB_WORKFLOW: Self = Self("github-workflow");
    pub const GITHUB_WORKFLOW_AI: Self = Self("github-workflow-ai");
    pub const GITHUB_WRAP: Self = Self("github-wrap");
    pub const GITHUB_X: Self = Self("github-x");
    pub const GITHUB_X_CIRCLE: Self = Self("github-x-circle");
    pub const GITHUB_ZAP: Self = Self("github-zap");
    pub const GITHUB_ZOOM_IN: Self = Self("github-zoom-in");
    pub const GITHUB_ZOOM_OUT: Self = Self("github-zoom-out");
    pub const GLOBE: Self = Self("globe");
    pub const GLOBE_HEMISPHERE_EAST: Self = Self("globe-hemisphere-east");
    pub const GLOBE_HEMISPHERE_WEST: Self = Self("globe-hemisphere-west");
    pub const GLOBE_SIMPLE: Self = Self("globe-simple");
    pub const GLOBE_SIMPLE_X: Self = Self("globe-simple-x");
    pub const GLOBE_STAND: Self = Self("globe-stand");
    pub const GLOBE_X: Self = Self("globe-x");
    pub const GOGGLES: Self = Self("goggles");
    pub const GOLF: Self = Self("golf");
    pub const GPS: Self = Self("gps");
    pub const GPS_FIX: Self = Self("gps-fix");
    pub const GPS_SLASH: Self = Self("gps-slash");
    pub const GRADIENT: Self = Self("gradient");
    pub const GRADUATION_CAP: Self = Self("graduation-cap");
    pub const GRAINS: Self = Self("grains");
    pub const GRAINS_SLASH: Self = Self("grains-slash");
    pub const GRAPH: Self = Self("graph");
    pub const GRAPHICS_CARD: Self = Self("graphics-card");
    pub const GREATER_THAN: Self = Self("greater-than");
    pub const GREATER_THAN_OR_EQUAL: Self = Self("greater-than-or-equal");
    pub const GRID_FOUR: Self = Self("grid-four");
    pub const GRID_NINE: Self = Self("grid-nine");
    pub const GUITAR: Self = Self("guitar");
    pub const HAIR_DRYER: Self = Self("hair-dryer");
    pub const HAMBURGER: Self = Self("hamburger");
    pub const HAMMER: Self = Self("hammer");
    pub const HAND: Self = Self("hand");
    pub const HAND_ARROW_DOWN: Self = Self("hand-arrow-down");
    pub const HAND_ARROW_UP: Self = Self("hand-arrow-up");
    pub const HAND_COINS: Self = Self("hand-coins");
    pub const HAND_DEPOSIT: Self = Self("hand-deposit");
    pub const HAND_EYE: Self = Self("hand-eye");
    pub const HAND_FIST: Self = Self("hand-fist");
    pub const HAND_GRABBING: Self = Self("hand-grabbing");
    pub const HAND_HEART: Self = Self("hand-heart");
    pub const HAND_PALM: Self = Self("hand-palm");
    pub const HAND_PEACE: Self = Self("hand-peace");
    pub const HAND_POINTING: Self = Self("hand-pointing");
    pub const HAND_SOAP: Self = Self("hand-soap");
    pub const HAND_SWIPE_LEFT: Self = Self("hand-swipe-left");
    pub const HAND_SWIPE_RIGHT: Self = Self("hand-swipe-right");
    pub const HAND_TAP: Self = Self("hand-tap");
    pub const HAND_WAVING: Self = Self("hand-waving");
    pub const HAND_WITHDRAW: Self = Self("hand-withdraw");
    pub const HANDBAG: Self = Self("handbag");
    pub const HANDBAG_SIMPLE: Self = Self("handbag-simple");
    pub const HANDS_CLAPPING: Self = Self("hands-clapping");
    pub const HANDS_PRAYING: Self = Self("hands-praying");
    pub const HANDSHAKE: Self = Self("handshake");
    pub const HARD_DRIVE: Self = Self("hard-drive");
    pub const HARD_DRIVES: Self = Self("hard-drives");
    pub const HARD_HAT: Self = Self("hard-hat");
    pub const HASH: Self = Self("hash");
    pub const HASH_STRAIGHT: Self = Self("hash-straight");
    pub const HEAD_CIRCUIT: Self = Self("head-circuit");
    pub const HEADLIGHTS: Self = Self("headlights");
    pub const HEADPHONES: Self = Self("headphones");
    pub const HEADSET: Self = Self("headset");
    pub const HEART: Self = Self("heart");
    pub const HEART_BREAK: Self = Self("heart-break");
    pub const HEART_HALF: Self = Self("heart-half");
    pub const HEART_STRAIGHT: Self = Self("heart-straight");
    pub const HEART_STRAIGHT_BREAK: Self = Self("heart-straight-break");
    pub const HEARTBEAT: Self = Self("heartbeat");
    pub const HEXAGON: Self = Self("hexagon");
    pub const HIGH_DEFINITION: Self = Self("high-definition");
    pub const HIGH_HEEL: Self = Self("high-heel");
    pub const HIGHLIGHTER: Self = Self("highlighter");
    pub const HIGHLIGHTER_CIRCLE: Self = Self("highlighter-circle");
    pub const HOCKEY: Self = Self("hockey");
    pub const HOODIE: Self = Self("hoodie");
    pub const HORSE: Self = Self("horse");
    pub const HOSPITAL: Self = Self("hospital");
    pub const HOURGLASS: Self = Self("hourglass");
    pub const HOURGLASS_HIGH: Self = Self("hourglass-high");
    pub const HOURGLASS_LOW: Self = Self("hourglass-low");
    pub const HOURGLASS_MEDIUM: Self = Self("hourglass-medium");
    pub const HOURGLASS_SIMPLE: Self = Self("hourglass-simple");
    pub const HOURGLASS_SIMPLE_HIGH: Self = Self("hourglass-simple-high");
    pub const HOURGLASS_SIMPLE_LOW: Self = Self("hourglass-simple-low");
    pub const HOURGLASS_SIMPLE_MEDIUM: Self = Self("hourglass-simple-medium");
    pub const HOUSE: Self = Self("house");
    pub const HOUSE_LINE: Self = Self("house-line");
    pub const HOUSE_SIMPLE: Self = Self("house-simple");
    pub const HURRICANE: Self = Self("hurricane");
    pub const ICE_CREAM: Self = Self("ice-cream");
    pub const IDENTIFICATION_BADGE: Self = Self("identification-badge");
    pub const IDENTIFICATION_CARD: Self = Self("identification-card");
    pub const IMAGE: Self = Self("image");
    pub const IMAGE_BROKEN: Self = Self("image-broken");
    pub const IMAGE_SQUARE: Self = Self("image-square");
    pub const IMAGES: Self = Self("images");
    pub const IMAGES_SQUARE: Self = Self("images-square");
    pub const INFINITY: Self = Self("infinity");
    pub const INFO: Self = Self("info");
    pub const INTERSECT: Self = Self("intersect");
    pub const INTERSECT_SQUARE: Self = Self("intersect-square");
    pub const INTERSECT_THREE: Self = Self("intersect-three");
    pub const INTERSECTION: Self = Self("intersection");
    pub const INVOICE: Self = Self("invoice");
    pub const ISLAND: Self = Self("island");
    pub const JAR: Self = Self("jar");
    pub const JAR_LABEL: Self = Self("jar-label");
    pub const JEEP: Self = Self("jeep");
    pub const JOYSTICK: Self = Self("joystick");
    pub const KANBAN: Self = Self("kanban");
    pub const KEY: Self = Self("key");
    pub const KEY_RETURN: Self = Self("key-return");
    pub const KEYBOARD: Self = Self("keyboard");
    pub const KEYHOLE: Self = Self("keyhole");
    pub const KNIFE: Self = Self("knife");
    pub const LADDER: Self = Self("ladder");
    pub const LADDER_SIMPLE: Self = Self("ladder-simple");
    pub const LAMP: Self = Self("lamp");
    pub const LAMP_PENDANT: Self = Self("lamp-pendant");
    pub const LAPTOP: Self = Self("laptop");
    pub const LASSO: Self = Self("lasso");
    pub const LAYOUT: Self = Self("layout");
    pub const LEAF: Self = Self("leaf");
    pub const LECTERN: Self = Self("lectern");
    pub const LEGO: Self = Self("lego");
    pub const LEGO_SMILEY: Self = Self("lego-smiley");
    pub const LESS_THAN: Self = Self("less-than");
    pub const LESS_THAN_OR_EQUAL: Self = Self("less-than-or-equal");
    pub const LETTER_CIRCLE_H: Self = Self("letter-circle-h");
    pub const LETTER_CIRCLE_P: Self = Self("letter-circle-p");
    pub const LETTER_CIRCLE_V: Self = Self("letter-circle-v");
    pub const LIFEBUOY: Self = Self("lifebuoy");
    pub const LIGHTBULB: Self = Self("lightbulb");
    pub const LIGHTBULB_FILAMENT: Self = Self("lightbulb-filament");
    pub const LIGHTHOUSE: Self = Self("lighthouse");
    pub const LIGHTNING: Self = Self("lightning");
    pub const LIGHTNING_A: Self = Self("lightning-a");
    pub const LIGHTNING_SLASH: Self = Self("lightning-slash");
    pub const LINE_SEGMENT: Self = Self("line-segment");
    pub const LINE_SEGMENTS: Self = Self("line-segments");
    pub const LINE_VERTICAL: Self = Self("line-vertical");
    pub const LINK: Self = Self("link");
    pub const LINK_BREAK: Self = Self("link-break");
    pub const LINK_SIMPLE: Self = Self("link-simple");
    pub const LINK_SIMPLE_BREAK: Self = Self("link-simple-break");
    pub const LINK_SIMPLE_HORIZONTAL: Self = Self("link-simple-horizontal");
    pub const LINK_SIMPLE_HORIZONTAL_BREAK: Self = Self("link-simple-horizontal-break");
    pub const LIST: Self = Self("list");
    pub const LIST_BULLETS: Self = Self("list-bullets");
    pub const LIST_CHECKS: Self = Self("list-checks");
    pub const LIST_DASHES: Self = Self("list-dashes");
    pub const LIST_HEART: Self = Self("list-heart");
    pub const LIST_MAGNIFYING_GLASS: Self = Self("list-magnifying-glass");
    pub const LIST_NUMBERS: Self = Self("list-numbers");
    pub const LIST_PLUS: Self = Self("list-plus");
    pub const LIST_STAR: Self = Self("list-star");
    pub const LOCK: Self = Self("lock");
    pub const LOCK_KEY: Self = Self("lock-key");
    pub const LOCK_KEY_OPEN: Self = Self("lock-key-open");
    pub const LOCK_LAMINATED: Self = Self("lock-laminated");
    pub const LOCK_LAMINATED_OPEN: Self = Self("lock-laminated-open");
    pub const LOCK_OPEN: Self = Self("lock-open");
    pub const LOCK_SIMPLE: Self = Self("lock-simple");
    pub const LOCK_SIMPLE_OPEN: Self = Self("lock-simple-open");
    pub const LOCKERS: Self = Self("lockers");
    pub const LOG: Self = Self("log");
    pub const MAGIC_WAND: Self = Self("magic-wand");
    pub const MAGNET: Self = Self("magnet");
    pub const MAGNET_STRAIGHT: Self = Self("magnet-straight");
    pub const MAGNIFYING_GLASS: Self = Self("magnifying-glass");
    pub const MAGNIFYING_GLASS_MINUS: Self = Self("magnifying-glass-minus");
    pub const MAGNIFYING_GLASS_PLUS: Self = Self("magnifying-glass-plus");
    pub const MAILBOX: Self = Self("mailbox");
    pub const MAP_PIN: Self = Self("map-pin");
    pub const MAP_PIN_AREA: Self = Self("map-pin-area");
    pub const MAP_PIN_LINE: Self = Self("map-pin-line");
    pub const MAP_PIN_PLUS: Self = Self("map-pin-plus");
    pub const MAP_PIN_SIMPLE: Self = Self("map-pin-simple");
    pub const MAP_PIN_SIMPLE_AREA: Self = Self("map-pin-simple-area");
    pub const MAP_PIN_SIMPLE_LINE: Self = Self("map-pin-simple-line");
    pub const MAP_TRIFOLD: Self = Self("map-trifold");
    pub const MARKER_CIRCLE: Self = Self("marker-circle");
    pub const MARTINI: Self = Self("martini");
    pub const MASK_HAPPY: Self = Self("mask-happy");
    pub const MASK_SAD: Self = Self("mask-sad");
    pub const MATH_OPERATIONS: Self = Self("math-operations");
    pub const MEDAL: Self = Self("medal");
    pub const MEDAL_MILITARY: Self = Self("medal-military");
    pub const MEGAPHONE: Self = Self("megaphone");
    pub const MEGAPHONE_SIMPLE: Self = Self("megaphone-simple");
    pub const MEMBER_OF: Self = Self("member-of");
    pub const MEMORY: Self = Self("memory");
    pub const METEOR: Self = Self("meteor");
    pub const METRONOME: Self = Self("metronome");
    pub const MICROPHONE: Self = Self("microphone");
    pub const MICROPHONE_SLASH: Self = Self("microphone-slash");
    pub const MICROPHONE_STAGE: Self = Self("microphone-stage");
    pub const MICROSCOPE: Self = Self("microscope");
    pub const MINUS: Self = Self("minus");
    pub const MINUS_CIRCLE: Self = Self("minus-circle");
    pub const MINUS_SQUARE: Self = Self("minus-square");
    pub const MONEY: Self = Self("money");
    pub const MONEY_WAVY: Self = Self("money-wavy");
    pub const MONITOR: Self = Self("monitor");
    pub const MONITOR_ARROW_UP: Self = Self("monitor-arrow-up");
    pub const MONITOR_PLAY: Self = Self("monitor-play");
    pub const MOON: Self = Self("moon");
    pub const MOON_STARS: Self = Self("moon-stars");
    pub const MOPED: Self = Self("moped");
    pub const MOPED_FRONT: Self = Self("moped-front");
    pub const MOSQUE: Self = Self("mosque");
    pub const MOTORCYCLE: Self = Self("motorcycle");
    pub const MOUNTAINS: Self = Self("mountains");
    pub const MOUSE: Self = Self("mouse");
    pub const MOUSE_LEFT_CLICK: Self = Self("mouse-left-click");
    pub const MOUSE_MIDDLE_CLICK: Self = Self("mouse-middle-click");
    pub const MOUSE_RIGHT_CLICK: Self = Self("mouse-right-click");
    pub const MOUSE_SCROLL: Self = Self("mouse-scroll");
    pub const MOUSE_SIMPLE: Self = Self("mouse-simple");
    pub const MUSIC_NOTE: Self = Self("music-note");
    pub const MUSIC_NOTE_SIMPLE: Self = Self("music-note-simple");
    pub const MUSIC_NOTES: Self = Self("music-notes");
    pub const MUSIC_NOTES_MINUS: Self = Self("music-notes-minus");
    pub const MUSIC_NOTES_PLUS: Self = Self("music-notes-plus");
    pub const MUSIC_NOTES_SIMPLE: Self = Self("music-notes-simple");
    pub const NAVIGATION_ARROW: Self = Self("navigation-arrow");
    pub const NEEDLE: Self = Self("needle");
    pub const NETWORK: Self = Self("network");
    pub const NETWORK_SLASH: Self = Self("network-slash");
    pub const NETWORK_X: Self = Self("network-x");
    pub const NEWSPAPER: Self = Self("newspaper");
    pub const NEWSPAPER_CLIPPING: Self = Self("newspaper-clipping");
    pub const NOT_EQUALS: Self = Self("not-equals");
    pub const NOT_MEMBER_OF: Self = Self("not-member-of");
    pub const NOT_SUBSET_OF: Self = Self("not-subset-of");
    pub const NOT_SUPERSET_OF: Self = Self("not-superset-of");
    pub const NOTCHES: Self = Self("notches");
    pub const NOTE: Self = Self("note");
    pub const NOTE_BLANK: Self = Self("note-blank");
    pub const NOTE_PENCIL: Self = Self("note-pencil");
    pub const NOTEBOOK: Self = Self("notebook");
    pub const NOTEPAD: Self = Self("notepad");
    pub const NOTIFICATION: Self = Self("notification");
    pub const NUCLEAR_PLANT: Self = Self("nuclear-plant");
    pub const NUMBER_CIRCLE_EIGHT: Self = Self("number-circle-eight");
    pub const NUMBER_CIRCLE_FIVE: Self = Self("number-circle-five");
    pub const NUMBER_CIRCLE_FOUR: Self = Self("number-circle-four");
    pub const NUMBER_CIRCLE_NINE: Self = Self("number-circle-nine");
    pub const NUMBER_CIRCLE_ONE: Self = Self("number-circle-one");
    pub const NUMBER_CIRCLE_SEVEN: Self = Self("number-circle-seven");
    pub const NUMBER_CIRCLE_SIX: Self = Self("number-circle-six");
    pub const NUMBER_CIRCLE_THREE: Self = Self("number-circle-three");
    pub const NUMBER_CIRCLE_TWO: Self = Self("number-circle-two");
    pub const NUMBER_CIRCLE_ZERO: Self = Self("number-circle-zero");
    pub const NUMBER_EIGHT: Self = Self("number-eight");
    pub const NUMBER_FIVE: Self = Self("number-five");
    pub const NUMBER_FOUR: Self = Self("number-four");
    pub const NUMBER_NINE: Self = Self("number-nine");
    pub const NUMBER_ONE: Self = Self("number-one");
    pub const NUMBER_SEVEN: Self = Self("number-seven");
    pub const NUMBER_SIX: Self = Self("number-six");
    pub const NUMBER_SQUARE_EIGHT: Self = Self("number-square-eight");
    pub const NUMBER_SQUARE_FIVE: Self = Self("number-square-five");
    pub const NUMBER_SQUARE_FOUR: Self = Self("number-square-four");
    pub const NUMBER_SQUARE_NINE: Self = Self("number-square-nine");
    pub const NUMBER_SQUARE_ONE: Self = Self("number-square-one");
    pub const NUMBER_SQUARE_SEVEN: Self = Self("number-square-seven");
    pub const NUMBER_SQUARE_SIX: Self = Self("number-square-six");
    pub const NUMBER_SQUARE_THREE: Self = Self("number-square-three");
    pub const NUMBER_SQUARE_TWO: Self = Self("number-square-two");
    pub const NUMBER_SQUARE_ZERO: Self = Self("number-square-zero");
    pub const NUMBER_THREE: Self = Self("number-three");
    pub const NUMBER_TWO: Self = Self("number-two");
    pub const NUMBER_ZERO: Self = Self("number-zero");
    pub const NUMPAD: Self = Self("numpad");
    pub const NUT: Self = Self("nut");
    pub const OCTAGON: Self = Self("octagon");
    pub const OFFICE_CHAIR: Self = Self("office-chair");
    pub const ONIGIRI: Self = Self("onigiri");
    pub const OPTION: Self = Self("option");
    pub const ORANGE: Self = Self("orange");
    pub const ORANGE_SLICE: Self = Self("orange-slice");
    pub const OVEN: Self = Self("oven");
    pub const PACKAGE: Self = Self("package");
    pub const PAINT_BRUSH: Self = Self("paint-brush");
    pub const PAINT_BRUSH_BROAD: Self = Self("paint-brush-broad");
    pub const PAINT_BRUSH_HOUSEHOLD: Self = Self("paint-brush-household");
    pub const PAINT_BUCKET: Self = Self("paint-bucket");
    pub const PAINT_ROLLER: Self = Self("paint-roller");
    pub const PALETTE: Self = Self("palette");
    pub const PANORAMA: Self = Self("panorama");
    pub const PANTS: Self = Self("pants");
    pub const PAPER_PLANE: Self = Self("paper-plane");
    pub const PAPER_PLANE_RIGHT: Self = Self("paper-plane-right");
    pub const PAPER_PLANE_TILT: Self = Self("paper-plane-tilt");
    pub const PAPERCLIP: Self = Self("paperclip");
    pub const PAPERCLIP_HORIZONTAL: Self = Self("paperclip-horizontal");
    pub const PARACHUTE: Self = Self("parachute");
    pub const PARAGRAPH: Self = Self("paragraph");
    pub const PARALLELOGRAM: Self = Self("parallelogram");
    pub const PARK: Self = Self("park");
    pub const PASSWORD: Self = Self("password");
    pub const PATH: Self = Self("path");
    pub const PAUSE: Self = Self("pause");
    pub const PAUSE_CIRCLE: Self = Self("pause-circle");
    pub const PAW_PRINT: Self = Self("paw-print");
    pub const PEACE: Self = Self("peace");
    pub const PEN: Self = Self("pen");
    pub const PEN_NIB: Self = Self("pen-nib");
    pub const PEN_NIB_STRAIGHT: Self = Self("pen-nib-straight");
    pub const PENCIL: Self = Self("pencil");
    pub const PENCIL_CIRCLE: Self = Self("pencil-circle");
    pub const PENCIL_LINE: Self = Self("pencil-line");
    pub const PENCIL_RULER: Self = Self("pencil-ruler");
    pub const PENCIL_SIMPLE: Self = Self("pencil-simple");
    pub const PENCIL_SIMPLE_LINE: Self = Self("pencil-simple-line");
    pub const PENCIL_SIMPLE_SLASH: Self = Self("pencil-simple-slash");
    pub const PENCIL_SLASH: Self = Self("pencil-slash");
    pub const PENTAGON: Self = Self("pentagon");
    pub const PENTAGRAM: Self = Self("pentagram");
    pub const PEPPER: Self = Self("pepper");
    pub const PERCENT: Self = Self("percent");
    pub const PERSON: Self = Self("person");
    pub const PERSON_ARMS_SPREAD: Self = Self("person-arms-spread");
    pub const PERSON_SIMPLE: Self = Self("person-simple");
    pub const PERSON_SIMPLE_BIKE: Self = Self("person-simple-bike");
    pub const PERSON_SIMPLE_CIRCLE: Self = Self("person-simple-circle");
    pub const PERSON_SIMPLE_HIKE: Self = Self("person-simple-hike");
    pub const PERSON_SIMPLE_RUN: Self = Self("person-simple-run");
    pub const PERSON_SIMPLE_SKI: Self = Self("person-simple-ski");
    pub const PERSON_SIMPLE_SNOWBOARD: Self = Self("person-simple-snowboard");
    pub const PERSON_SIMPLE_SWIM: Self = Self("person-simple-swim");
    pub const PERSON_SIMPLE_TAI_CHI: Self = Self("person-simple-tai-chi");
    pub const PERSON_SIMPLE_THROW: Self = Self("person-simple-throw");
    pub const PERSON_SIMPLE_WALK: Self = Self("person-simple-walk");
    pub const PERSPECTIVE: Self = Self("perspective");
    pub const PHONE: Self = Self("phone");
    pub const PHONE_CALL: Self = Self("phone-call");
    pub const PHONE_DISCONNECT: Self = Self("phone-disconnect");
    pub const PHONE_INCOMING: Self = Self("phone-incoming");
    pub const PHONE_LIST: Self = Self("phone-list");
    pub const PHONE_OUTGOING: Self = Self("phone-outgoing");
    pub const PHONE_PAUSE: Self = Self("phone-pause");
    pub const PHONE_PLUS: Self = Self("phone-plus");
    pub const PHONE_SLASH: Self = Self("phone-slash");
    pub const PHONE_TRANSFER: Self = Self("phone-transfer");
    pub const PHONE_X: Self = Self("phone-x");
    pub const PI: Self = Self("pi");
    pub const PIANO_KEYS: Self = Self("piano-keys");
    pub const PICNIC_TABLE: Self = Self("picnic-table");
    pub const PICTURE_IN_PICTURE: Self = Self("picture-in-picture");
    pub const PIGGY_BANK: Self = Self("piggy-bank");
    pub const PILL: Self = Self("pill");
    pub const PING_PONG: Self = Self("ping-pong");
    pub const PINT_GLASS: Self = Self("pint-glass");
    pub const PINWHEEL: Self = Self("pinwheel");
    pub const PIPE: Self = Self("pipe");
    pub const PIPE_WRENCH: Self = Self("pipe-wrench");
    pub const PIZZA: Self = Self("pizza");
    pub const PLACEHOLDER: Self = Self("placeholder");
    pub const PLANET: Self = Self("planet");
    pub const PLANT: Self = Self("plant");
    pub const PLAY: Self = Self("play");
    pub const PLAY_CIRCLE: Self = Self("play-circle");
    pub const PLAY_PAUSE: Self = Self("play-pause");
    pub const PLAYLIST: Self = Self("playlist");
    pub const PLUG: Self = Self("plug");
    pub const PLUG_CHARGING: Self = Self("plug-charging");
    pub const PLUGS: Self = Self("plugs");
    pub const PLUGS_CONNECTED: Self = Self("plugs-connected");
    pub const PLUS: Self = Self("plus");
    pub const PLUS_CIRCLE: Self = Self("plus-circle");
    pub const PLUS_MINUS: Self = Self("plus-minus");
    pub const PLUS_SQUARE: Self = Self("plus-square");
    pub const POKER_CHIP: Self = Self("poker-chip");
    pub const POLICE_CAR: Self = Self("police-car");
    pub const POLYGON: Self = Self("polygon");
    pub const POPCORN: Self = Self("popcorn");
    pub const POPSICLE: Self = Self("popsicle");
    pub const POTTED_PLANT: Self = Self("potted-plant");
    pub const POWER: Self = Self("power");
    pub const PRESCRIPTION: Self = Self("prescription");
    pub const PRESENTATION: Self = Self("presentation");
    pub const PRESENTATION_CHART: Self = Self("presentation-chart");
    pub const PRINTER: Self = Self("printer");
    pub const PROHIBIT: Self = Self("prohibit");
    pub const PROHIBIT_INSET: Self = Self("prohibit-inset");
    pub const PROJECTOR_SCREEN: Self = Self("projector-screen");
    pub const PROJECTOR_SCREEN_CHART: Self = Self("projector-screen-chart");
    pub const PULSE: Self = Self("pulse");
    pub const PUSH_PIN: Self = Self("push-pin");
    pub const PUSH_PIN_SIMPLE: Self = Self("push-pin-simple");
    pub const PUSH_PIN_SIMPLE_SLASH: Self = Self("push-pin-simple-slash");
    pub const PUSH_PIN_SLASH: Self = Self("push-pin-slash");
    pub const PUZZLE_PIECE: Self = Self("puzzle-piece");
    pub const QR_CODE: Self = Self("qr-code");
    pub const QUESTION: Self = Self("question");
    pub const QUESTION_MARK: Self = Self("question-mark");
    pub const QUEUE: Self = Self("queue");
    pub const QUOTES: Self = Self("quotes");
    pub const RABBIT: Self = Self("rabbit");
    pub const RACQUET: Self = Self("racquet");
    pub const RADICAL: Self = Self("radical");
    pub const RADIO: Self = Self("radio");
    pub const RADIO_BUTTON: Self = Self("radio-button");
    pub const RADIOACTIVE: Self = Self("radioactive");
    pub const RAINBOW: Self = Self("rainbow");
    pub const RAINBOW_CLOUD: Self = Self("rainbow-cloud");
    pub const RANKING: Self = Self("ranking");
    pub const RECEIPT: Self = Self("receipt");
    pub const RECEIPT_X: Self = Self("receipt-x");
    pub const RECORD: Self = Self("record");
    pub const RECTANGLE: Self = Self("rectangle");
    pub const RECTANGLE_DASHED: Self = Self("rectangle-dashed");
    pub const RECYCLE: Self = Self("recycle");
    pub const REPEAT: Self = Self("repeat");
    pub const REPEAT_ONCE: Self = Self("repeat-once");
    pub const RESIZE: Self = Self("resize");
    pub const REWIND: Self = Self("rewind");
    pub const REWIND_CIRCLE: Self = Self("rewind-circle");
    pub const ROAD_HORIZON: Self = Self("road-horizon");
    pub const ROBOT: Self = Self("robot");
    pub const ROCKET: Self = Self("rocket");
    pub const ROCKET_LAUNCH: Self = Self("rocket-launch");
    pub const ROWS: Self = Self("rows");
    pub const ROWS_PLUS_BOTTOM: Self = Self("rows-plus-bottom");
    pub const ROWS_PLUS_TOP: Self = Self("rows-plus-top");
    pub const RSS: Self = Self("rss");
    pub const RSS_SIMPLE: Self = Self("rss-simple");
    pub const RUG: Self = Self("rug");
    pub const RULER: Self = Self("ruler");
    pub const SAILBOAT: Self = Self("sailboat");
    pub const SCALES: Self = Self("scales");
    pub const SCAN: Self = Self("scan");
    pub const SCAN_SMILEY: Self = Self("scan-smiley");
    pub const SCISSORS: Self = Self("scissors");
    pub const SCOOTER: Self = Self("scooter");
    pub const SCREENCAST: Self = Self("screencast");
    pub const SCREWDRIVER: Self = Self("screwdriver");
    pub const SCRIBBLE: Self = Self("scribble");
    pub const SCRIBBLE_LOOP: Self = Self("scribble-loop");
    pub const SCROLL: Self = Self("scroll");
    pub const SEAL: Self = Self("seal");
    pub const SEAL_CHECK: Self = Self("seal-check");
    pub const SEAL_PERCENT: Self = Self("seal-percent");
    pub const SEAL_QUESTION: Self = Self("seal-question");
    pub const SEAL_WARNING: Self = Self("seal-warning");
    pub const SEAT: Self = Self("seat");
    pub const SEATBELT: Self = Self("seatbelt");
    pub const SECURITY_CAMERA: Self = Self("security-camera");
    pub const SELECTION: Self = Self("selection");
    pub const SELECTION_ALL: Self = Self("selection-all");
    pub const SELECTION_BACKGROUND: Self = Self("selection-background");
    pub const SELECTION_FOREGROUND: Self = Self("selection-foreground");
    pub const SELECTION_INVERSE: Self = Self("selection-inverse");
    pub const SELECTION_PLUS: Self = Self("selection-plus");
    pub const SELECTION_SLASH: Self = Self("selection-slash");
    pub const SHAPES: Self = Self("shapes");
    pub const SHARE: Self = Self("share");
    pub const SHARE_FAT: Self = Self("share-fat");
    pub const SHARE_NETWORK: Self = Self("share-network");
    pub const SHIELD: Self = Self("shield");
    pub const SHIELD_CHECK: Self = Self("shield-check");
    pub const SHIELD_CHECKERED: Self = Self("shield-checkered");
    pub const SHIELD_CHEVRON: Self = Self("shield-chevron");
    pub const SHIELD_PLUS: Self = Self("shield-plus");
    pub const SHIELD_SLASH: Self = Self("shield-slash");
    pub const SHIELD_STAR: Self = Self("shield-star");
    pub const SHIELD_WARNING: Self = Self("shield-warning");
    pub const SHIPPING_CONTAINER: Self = Self("shipping-container");
    pub const SHIRT_FOLDED: Self = Self("shirt-folded");
    pub const SHOOTING_STAR: Self = Self("shooting-star");
    pub const SHOPPING_BAG: Self = Self("shopping-bag");
    pub const SHOPPING_BAG_OPEN: Self = Self("shopping-bag-open");
    pub const SHOPPING_CART: Self = Self("shopping-cart");
    pub const SHOPPING_CART_SIMPLE: Self = Self("shopping-cart-simple");
    pub const SHOVEL: Self = Self("shovel");
    pub const SHOWER: Self = Self("shower");
    pub const SHRIMP: Self = Self("shrimp");
    pub const SHUFFLE: Self = Self("shuffle");
    pub const SHUFFLE_ANGULAR: Self = Self("shuffle-angular");
    pub const SHUFFLE_SIMPLE: Self = Self("shuffle-simple");
    pub const SIDEBAR: Self = Self("sidebar");
    pub const SIDEBAR_SIMPLE: Self = Self("sidebar-simple");
    pub const SIGMA: Self = Self("sigma");
    pub const SIGN_IN: Self = Self("sign-in");
    pub const SIGN_OUT: Self = Self("sign-out");
    pub const SIGNATURE: Self = Self("signature");
    pub const SIGNPOST: Self = Self("signpost");
    pub const SIM_CARD: Self = Self("sim-card");
    pub const SIREN: Self = Self("siren");
    pub const SKIP_BACK: Self = Self("skip-back");
    pub const SKIP_BACK_CIRCLE: Self = Self("skip-back-circle");
    pub const SKIP_FORWARD: Self = Self("skip-forward");
    pub const SKIP_FORWARD_CIRCLE: Self = Self("skip-forward-circle");
    pub const SKULL: Self = Self("skull");
    pub const SLIDERS: Self = Self("sliders");
    pub const SLIDERS_HORIZONTAL: Self = Self("sliders-horizontal");
    pub const SLIDESHOW: Self = Self("slideshow");
    pub const SMILEY: Self = Self("smiley");
    pub const SMILEY_ANGRY: Self = Self("smiley-angry");
    pub const SMILEY_BLANK: Self = Self("smiley-blank");
    pub const SMILEY_MEH: Self = Self("smiley-meh");
    pub const SMILEY_MELTING: Self = Self("smiley-melting");
    pub const SMILEY_NERVOUS: Self = Self("smiley-nervous");
    pub const SMILEY_SAD: Self = Self("smiley-sad");
    pub const SMILEY_STICKER: Self = Self("smiley-sticker");
    pub const SMILEY_WINK: Self = Self("smiley-wink");
    pub const SMILEY_X_EYES: Self = Self("smiley-x-eyes");
    pub const SNEAKER: Self = Self("sneaker");
    pub const SNEAKER_MOVE: Self = Self("sneaker-move");
    pub const SNOWFLAKE: Self = Self("snowflake");
    pub const SOCCER_BALL: Self = Self("soccer-ball");
    pub const SOCK: Self = Self("sock");
    pub const SOLAR_PANEL: Self = Self("solar-panel");
    pub const SOLAR_ROOF: Self = Self("solar-roof");
    pub const SORT_ASCENDING: Self = Self("sort-ascending");
    pub const SORT_DESCENDING: Self = Self("sort-descending");
    pub const SPADE: Self = Self("spade");
    pub const SPARKLE: Self = Self("sparkle");
    pub const SPEAKER_HIFI: Self = Self("speaker-hifi");
    pub const SPEAKER_HIGH: Self = Self("speaker-high");
    pub const SPEAKER_LOW: Self = Self("speaker-low");
    pub const SPEAKER_NONE: Self = Self("speaker-none");
    pub const SPEAKER_SIMPLE_HIGH: Self = Self("speaker-simple-high");
    pub const SPEAKER_SIMPLE_LOW: Self = Self("speaker-simple-low");
    pub const SPEAKER_SIMPLE_NONE: Self = Self("speaker-simple-none");
    pub const SPEAKER_SIMPLE_SLASH: Self = Self("speaker-simple-slash");
    pub const SPEAKER_SIMPLE_X: Self = Self("speaker-simple-x");
    pub const SPEAKER_SLASH: Self = Self("speaker-slash");
    pub const SPEAKER_X: Self = Self("speaker-x");
    pub const SPEEDOMETER: Self = Self("speedometer");
    pub const SPHERE: Self = Self("sphere");
    pub const SPINNER: Self = Self("spinner");
    pub const SPINNER_BALL: Self = Self("spinner-ball");
    pub const SPINNER_GAP: Self = Self("spinner-gap");
    pub const SPIRAL: Self = Self("spiral");
    pub const SPLIT_HORIZONTAL: Self = Self("split-horizontal");
    pub const SPLIT_VERTICAL: Self = Self("split-vertical");
    pub const SPRAY_BOTTLE: Self = Self("spray-bottle");
    pub const SQUARE: Self = Self("square");
    pub const SQUARE_HALF: Self = Self("square-half");
    pub const SQUARE_HALF_BOTTOM: Self = Self("square-half-bottom");
    pub const SQUARE_SPLIT_HORIZONTAL: Self = Self("square-split-horizontal");
    pub const SQUARE_SPLIT_VERTICAL: Self = Self("square-split-vertical");
    pub const SQUARES_FOUR: Self = Self("squares-four");
    pub const STACK: Self = Self("stack");
    pub const STACK_MINUS: Self = Self("stack-minus");
    pub const STACK_PLUS: Self = Self("stack-plus");
    pub const STACK_SIMPLE: Self = Self("stack-simple");
    pub const STAIRS: Self = Self("stairs");
    pub const STAMP: Self = Self("stamp");
    pub const STANDARD_DEFINITION: Self = Self("standard-definition");
    pub const STAR: Self = Self("star");
    pub const STAR_AND_CRESCENT: Self = Self("star-and-crescent");
    pub const STAR_FOUR: Self = Self("star-four");
    pub const STAR_HALF: Self = Self("star-half");
    pub const STAR_OF_DAVID: Self = Self("star-of-david");
    pub const STEERING_WHEEL: Self = Self("steering-wheel");
    pub const STEPS: Self = Self("steps");
    pub const STETHOSCOPE: Self = Self("stethoscope");
    pub const STICKER: Self = Self("sticker");
    pub const STOOL: Self = Self("stool");
    pub const STOP: Self = Self("stop");
    pub const STOP_CIRCLE: Self = Self("stop-circle");
    pub const STOREFRONT: Self = Self("storefront");
    pub const STRATEGY: Self = Self("strategy");
    pub const STUDENT: Self = Self("student");
    pub const SUBSET_OF: Self = Self("subset-of");
    pub const SUBSET_PROPER_OF: Self = Self("subset-proper-of");
    pub const SUBTITLES: Self = Self("subtitles");
    pub const SUBTITLES_SLASH: Self = Self("subtitles-slash");
    pub const SUBTRACT: Self = Self("subtract");
    pub const SUBTRACT_SQUARE: Self = Self("subtract-square");
    pub const SUBWAY: Self = Self("subway");
    pub const SUITCASE: Self = Self("suitcase");
    pub const SUITCASE_ROLLING: Self = Self("suitcase-rolling");
    pub const SUITCASE_SIMPLE: Self = Self("suitcase-simple");
    pub const SUN: Self = Self("sun");
    pub const SUN_DIM: Self = Self("sun-dim");
    pub const SUN_HORIZON: Self = Self("sun-horizon");
    pub const SUNGLASSES: Self = Self("sunglasses");
    pub const SUPERSET_OF: Self = Self("superset-of");
    pub const SUPERSET_PROPER_OF: Self = Self("superset-proper-of");
    pub const SWAP: Self = Self("swap");
    pub const SWATCHES: Self = Self("swatches");
    pub const SWIMMING_POOL: Self = Self("swimming-pool");
    pub const SWORD: Self = Self("sword");
    pub const SYNAGOGUE: Self = Self("synagogue");
    pub const SYRINGE: Self = Self("syringe");
    pub const T_SHIRT: Self = Self("t-shirt");
    pub const TABLE: Self = Self("table");
    pub const TABS: Self = Self("tabs");
    pub const TAG: Self = Self("tag");
    pub const TAG_CHEVRON: Self = Self("tag-chevron");
    pub const TAG_SIMPLE: Self = Self("tag-simple");
    pub const TARGET: Self = Self("target");
    pub const TAXI: Self = Self("taxi");
    pub const TEA_BAG: Self = Self("tea-bag");
    pub const TELEVISION: Self = Self("television");
    pub const TELEVISION_SIMPLE: Self = Self("television-simple");
    pub const TENNIS_BALL: Self = Self("tennis-ball");
    pub const TENT: Self = Self("tent");
    pub const TERMINAL: Self = Self("terminal");
    pub const TERMINAL_WINDOW: Self = Self("terminal-window");
    pub const TEST_TUBE: Self = Self("test-tube");
    pub const TEXT_A_UNDERLINE: Self = Self("text-a-underline");
    pub const TEXT_AA: Self = Self("text-aa");
    pub const TEXT_ALIGN_CENTER: Self = Self("text-align-center");
    pub const TEXT_ALIGN_JUSTIFY: Self = Self("text-align-justify");
    pub const TEXT_ALIGN_LEFT: Self = Self("text-align-left");
    pub const TEXT_ALIGN_RIGHT: Self = Self("text-align-right");
    pub const TEXT_B: Self = Self("text-b");
    pub const TEXT_COLUMNS: Self = Self("text-columns");
    pub const TEXT_H: Self = Self("text-h");
    pub const TEXT_H_FIVE: Self = Self("text-h-five");
    pub const TEXT_H_FOUR: Self = Self("text-h-four");
    pub const TEXT_H_ONE: Self = Self("text-h-one");
    pub const TEXT_H_SIX: Self = Self("text-h-six");
    pub const TEXT_H_THREE: Self = Self("text-h-three");
    pub const TEXT_H_TWO: Self = Self("text-h-two");
    pub const TEXT_INDENT: Self = Self("text-indent");
    pub const TEXT_ITALIC: Self = Self("text-italic");
    pub const TEXT_OUTDENT: Self = Self("text-outdent");
    pub const TEXT_STRIKETHROUGH: Self = Self("text-strikethrough");
    pub const TEXT_SUBSCRIPT: Self = Self("text-subscript");
    pub const TEXT_SUPERSCRIPT: Self = Self("text-superscript");
    pub const TEXT_T: Self = Self("text-t");
    pub const TEXT_T_SLASH: Self = Self("text-t-slash");
    pub const TEXT_UNDERLINE: Self = Self("text-underline");
    pub const TEXTBOX: Self = Self("textbox");
    pub const THERMOMETER: Self = Self("thermometer");
    pub const THERMOMETER_COLD: Self = Self("thermometer-cold");
    pub const THERMOMETER_HOT: Self = Self("thermometer-hot");
    pub const THERMOMETER_SIMPLE: Self = Self("thermometer-simple");
    pub const THREE_D: Self = Self("three-d");
    pub const THUMBS_DOWN: Self = Self("thumbs-down");
    pub const THUMBS_UP: Self = Self("thumbs-up");
    pub const TICKET: Self = Self("ticket");
    pub const TILDE: Self = Self("tilde");
    pub const TIMER: Self = Self("timer");
    pub const TIP_JAR: Self = Self("tip-jar");
    pub const TIPI: Self = Self("tipi");
    pub const TIRE: Self = Self("tire");
    pub const TOGGLE_LEFT: Self = Self("toggle-left");
    pub const TOGGLE_RIGHT: Self = Self("toggle-right");
    pub const TOILET: Self = Self("toilet");
    pub const TOILET_PAPER: Self = Self("toilet-paper");
    pub const TOOLBOX: Self = Self("toolbox");
    pub const TOOTH: Self = Self("tooth");
    pub const TORNADO: Self = Self("tornado");
    pub const TOTE: Self = Self("tote");
    pub const TOTE_SIMPLE: Self = Self("tote-simple");
    pub const TOWEL: Self = Self("towel");
    pub const TRACTOR: Self = Self("tractor");
    pub const TRADEMARK: Self = Self("trademark");
    pub const TRADEMARK_REGISTERED: Self = Self("trademark-registered");
    pub const TRAFFIC_CONE: Self = Self("traffic-cone");
    pub const TRAFFIC_SIGN: Self = Self("traffic-sign");
    pub const TRAFFIC_SIGNAL: Self = Self("traffic-signal");
    pub const TRAIN: Self = Self("train");
    pub const TRAIN_REGIONAL: Self = Self("train-regional");
    pub const TRAIN_SIMPLE: Self = Self("train-simple");
    pub const TRAM: Self = Self("tram");
    pub const TRANSLATE: Self = Self("translate");
    pub const TRASH: Self = Self("trash");
    pub const TRASH_SIMPLE: Self = Self("trash-simple");
    pub const TRAY: Self = Self("tray");
    pub const TRAY_ARROW_DOWN: Self = Self("tray-arrow-down");
    pub const TRAY_ARROW_UP: Self = Self("tray-arrow-up");
    pub const TREASURE_CHEST: Self = Self("treasure-chest");
    pub const TREE: Self = Self("tree");
    pub const TREE_EVERGREEN: Self = Self("tree-evergreen");
    pub const TREE_PALM: Self = Self("tree-palm");
    pub const TREE_STRUCTURE: Self = Self("tree-structure");
    pub const TREE_VIEW: Self = Self("tree-view");
    pub const TREND_DOWN: Self = Self("trend-down");
    pub const TREND_UP: Self = Self("trend-up");
    pub const TRIANGLE: Self = Self("triangle");
    pub const TRIANGLE_DASHED: Self = Self("triangle-dashed");
    pub const TROLLEY: Self = Self("trolley");
    pub const TROLLEY_SUITCASE: Self = Self("trolley-suitcase");
    pub const TROPHY: Self = Self("trophy");
    pub const TRUCK: Self = Self("truck");
    pub const TRUCK_TRAILER: Self = Self("truck-trailer");
    pub const UMBRELLA: Self = Self("umbrella");
    pub const UMBRELLA_SIMPLE: Self = Self("umbrella-simple");
    pub const UNION: Self = Self("union");
    pub const UNITE: Self = Self("unite");
    pub const UNITE_SQUARE: Self = Self("unite-square");
    pub const UPLOAD: Self = Self("upload");
    pub const UPLOAD_SIMPLE: Self = Self("upload-simple");
    pub const USB: Self = Self("usb");
    pub const USER: Self = Self("user");
    pub const USER_CHECK: Self = Self("user-check");
    pub const USER_CIRCLE: Self = Self("user-circle");
    pub const USER_CIRCLE_CHECK: Self = Self("user-circle-check");
    pub const USER_CIRCLE_DASHED: Self = Self("user-circle-dashed");
    pub const USER_CIRCLE_GEAR: Self = Self("user-circle-gear");
    pub const USER_CIRCLE_MINUS: Self = Self("user-circle-minus");
    pub const USER_CIRCLE_PLUS: Self = Self("user-circle-plus");
    pub const USER_FOCUS: Self = Self("user-focus");
    pub const USER_GEAR: Self = Self("user-gear");
    pub const USER_LIST: Self = Self("user-list");
    pub const USER_MINUS: Self = Self("user-minus");
    pub const USER_PLUS: Self = Self("user-plus");
    pub const USER_RECTANGLE: Self = Self("user-rectangle");
    pub const USER_SOUND: Self = Self("user-sound");
    pub const USER_SQUARE: Self = Self("user-square");
    pub const USER_SWITCH: Self = Self("user-switch");
    pub const USERS: Self = Self("users");
    pub const USERS_FOUR: Self = Self("users-four");
    pub const USERS_THREE: Self = Self("users-three");
    pub const VAN: Self = Self("van");
    pub const VAULT: Self = Self("vault");
    pub const VECTOR_THREE: Self = Self("vector-three");
    pub const VECTOR_TWO: Self = Self("vector-two");
    pub const VIBRATE: Self = Self("vibrate");
    pub const VIDEO: Self = Self("video");
    pub const VIDEO_CAMERA: Self = Self("video-camera");
    pub const VIDEO_CAMERA_SLASH: Self = Self("video-camera-slash");
    pub const VIDEO_CONFERENCE: Self = Self("video-conference");
    pub const VIGNETTE: Self = Self("vignette");
    pub const VINYL_RECORD: Self = Self("vinyl-record");
    pub const VIRTUAL_REALITY: Self = Self("virtual-reality");
    pub const VIRUS: Self = Self("virus");
    pub const VISOR: Self = Self("visor");
    pub const VOICEMAIL: Self = Self("voicemail");
    pub const VOLLEYBALL: Self = Self("volleyball");
    pub const WALL: Self = Self("wall");
    pub const WALLET: Self = Self("wallet");
    pub const WAREHOUSE: Self = Self("warehouse");
    pub const WARNING: Self = Self("warning");
    pub const WARNING_CIRCLE: Self = Self("warning-circle");
    pub const WARNING_DIAMOND: Self = Self("warning-diamond");
    pub const WARNING_OCTAGON: Self = Self("warning-octagon");
    pub const WASHING_MACHINE: Self = Self("washing-machine");
    pub const WATCH: Self = Self("watch");
    pub const WAVE_SAWTOOTH: Self = Self("wave-sawtooth");
    pub const WAVE_SINE: Self = Self("wave-sine");
    pub const WAVE_SQUARE: Self = Self("wave-square");
    pub const WAVE_TRIANGLE: Self = Self("wave-triangle");
    pub const WAVEFORM: Self = Self("waveform");
    pub const WAVEFORM_SLASH: Self = Self("waveform-slash");
    pub const WAVES: Self = Self("waves");
    pub const WEBCAM: Self = Self("webcam");
    pub const WEBCAM_SLASH: Self = Self("webcam-slash");
    pub const WHEELCHAIR: Self = Self("wheelchair");
    pub const WHEELCHAIR_MOTION: Self = Self("wheelchair-motion");
    pub const WIFI_HIGH: Self = Self("wifi-high");
    pub const WIFI_LOW: Self = Self("wifi-low");
    pub const WIFI_MEDIUM: Self = Self("wifi-medium");
    pub const WIFI_NONE: Self = Self("wifi-none");
    pub const WIFI_SLASH: Self = Self("wifi-slash");
    pub const WIFI_X: Self = Self("wifi-x");
    pub const WIND: Self = Self("wind");
    pub const WINDMILL: Self = Self("windmill");
    pub const WINE: Self = Self("wine");
    pub const WRENCH: Self = Self("wrench");
    pub const X: Self = Self("x");
    pub const X_CIRCLE: Self = Self("x-circle");
    pub const X_SQUARE: Self = Self("x-square");
    pub const YARN: Self = Self("yarn");
    pub const YIN_YANG: Self = Self("yin-yang");
}

/// In alphabetical order.
pub static NAMES: [&str; 1813] = [
    "acorn",
    "address-book",
    "address-book-tabs",
    "air-traffic-control",
    "airplane",
    "airplane-in-flight",
    "airplane-landing",
    "airplane-takeoff",
    "airplane-taxiing",
    "airplane-tilt",
    "airplay",
    "alarm",
    "alien",
    "align-bottom",
    "align-bottom-simple",
    "align-center-horizontal",
    "align-center-horizontal-simple",
    "align-center-vertical",
    "align-center-vertical-simple",
    "align-left",
    "align-left-simple",
    "align-right",
    "align-right-simple",
    "align-top",
    "align-top-simple",
    "ambulance",
    "anchor",
    "anchor-simple",
    "angle",
    "aperture",
    "app-window",
    "approximate-equals",
    "archive",
    "armchair",
    "arrow-arc-left",
    "arrow-arc-right",
    "arrow-bend-double-up-left",
    "arrow-bend-double-up-right",
    "arrow-bend-down-left",
    "arrow-bend-down-right",
    "arrow-bend-left-down",
    "arrow-bend-left-up",
    "arrow-bend-right-down",
    "arrow-bend-right-up",
    "arrow-bend-up-left",
    "arrow-bend-up-right",
    "arrow-circle-down",
    "arrow-circle-down-left",
    "arrow-circle-down-right",
    "arrow-circle-left",
    "arrow-circle-right",
    "arrow-circle-up",
    "arrow-circle-up-left",
    "arrow-circle-up-right",
    "arrow-clockwise",
    "arrow-counter-clockwise",
    "arrow-down",
    "arrow-down-left",
    "arrow-down-right",
    "arrow-elbow-down-left",
    "arrow-elbow-down-right",
    "arrow-elbow-left",
    "arrow-elbow-left-down",
    "arrow-elbow-left-up",
    "arrow-elbow-right",
    "arrow-elbow-right-down",
    "arrow-elbow-right-up",
    "arrow-elbow-up-left",
    "arrow-elbow-up-right",
    "arrow-fat-down",
    "arrow-fat-left",
    "arrow-fat-line-down",
    "arrow-fat-line-left",
    "arrow-fat-line-right",
    "arrow-fat-line-up",
    "arrow-fat-lines-down",
    "arrow-fat-lines-left",
    "arrow-fat-lines-right",
    "arrow-fat-lines-up",
    "arrow-fat-right",
    "arrow-fat-up",
    "arrow-left",
    "arrow-line-down",
    "arrow-line-down-left",
    "arrow-line-down-right",
    "arrow-line-left",
    "arrow-line-right",
    "arrow-line-up",
    "arrow-line-up-left",
    "arrow-line-up-right",
    "arrow-right",
    "arrow-square-down",
    "arrow-square-down-left",
    "arrow-square-down-right",
    "arrow-square-in",
    "arrow-square-left",
    "arrow-square-out",
    "arrow-square-right",
    "arrow-square-up",
    "arrow-square-up-left",
    "arrow-square-up-right",
    "arrow-u-down-left",
    "arrow-u-down-right",
    "arrow-u-left-down",
    "arrow-u-left-up",
    "arrow-u-right-down",
    "arrow-u-right-up",
    "arrow-u-up-left",
    "arrow-u-up-right",
    "arrow-up",
    "arrow-up-left",
    "arrow-up-right",
    "arrows-clockwise",
    "arrows-counter-clockwise",
    "arrows-down-up",
    "arrows-horizontal",
    "arrows-in",
    "arrows-in-cardinal",
    "arrows-in-line-horizontal",
    "arrows-in-line-vertical",
    "arrows-in-simple",
    "arrows-left-right",
    "arrows-merge",
    "arrows-out",
    "arrows-out-cardinal",
    "arrows-out-line-horizontal",
    "arrows-out-line-vertical",
    "arrows-out-simple",
    "arrows-split",
    "arrows-vertical",
    "article",
    "article-medium",
    "article-ny-times",
    "asclepius",
    "asterisk",
    "asterisk-simple",
    "at",
    "atom",
    "avocado",
    "axe",
    "baby",
    "baby-carriage",
    "backpack",
    "backspace",
    "bag",
    "bag-simple",
    "balloon",
    "bandaids",
    "bank",
    "barbell",
    "barcode",
    "barn",
    "barricade",
    "baseball",
    "baseball-cap",
    "baseball-helmet",
    "basket",
    "basketball",
    "bathtub",
    "battery-charging",
    "battery-charging-vertical",
    "battery-empty",
    "battery-full",
    "battery-high",
    "battery-low",
    "battery-medium",
    "battery-plus",
    "battery-plus-vertical",
    "battery-vertical-empty",
    "battery-vertical-full",
    "battery-vertical-high",
    "battery-vertical-low",
    "battery-vertical-medium",
    "battery-warning",
    "battery-warning-vertical",
    "beach-ball",
    "beanie",
    "bed",
    "beer-bottle",
    "beer-stein",
    "bell",
    "bell-ringing",
    "bell-simple",
    "bell-simple-ringing",
    "bell-simple-slash",
    "bell-simple-z",
    "bell-slash",
    "bell-z",
    "belt",
    "bezier-curve",
    "bicycle",
    "binary",
    "binoculars",
    "biohazard",
    "bird",
    "blueprint",
    "bluetooth",
    "bluetooth-connected",
    "bluetooth-slash",
    "bluetooth-x",
    "boat",
    "bomb",
    "bone",
    "book",
    "book-bookmark",
    "book-open",
    "book-open-text",
    "book-open-user",
    "bookmark",
    "bookmark-simple",
    "bookmarks",
    "bookmarks-simple",
    "books",
    "boot",
    "boules",
    "bounding-box",
    "bowl-food",
    "bowl-steam",
    "bowling-ball",
    "box-arrow-down",
    "box-arrow-up",
    "boxing-glove",
    "brackets-angle",
    "brackets-curly",
    "brackets-round",
    "brackets-square",
    "brain",
    "brandy",
    "bread",
    "bridge",
    "briefcase",
    "briefcase-metal",
    "broadcast",
    "broom",
    "browser",
    "browsers",
    "bug",
    "bug-beetle",
    "bug-droid",
    "building",
    "building-apartment",
    "building-office",
    "buildings",
    "bulldozer",
    "bus",
    "butterfly",
    "cable-car",
    "cactus",
    "cake",
    "calculator",
    "calendar",
    "calendar-blank",
    "calendar-check",
    "calendar-dot",
    "calendar-dots",
    "calendar-heart",
    "calendar-minus",
    "calendar-plus",
    "calendar-slash",
    "calendar-star",
    "calendar-x",
    "call-bell",
    "camera",
    "camera-plus",
    "camera-rotate",
    "camera-slash",
    "campfire",
    "car",
    "car-battery",
    "car-profile",
    "car-simple",
    "cardholder",
    "cards",
    "cards-three",
    "caret-circle-double-down",
    "caret-circle-double-left",
    "caret-circle-double-right",
    "caret-circle-double-up",
    "caret-circle-down",
    "caret-circle-left",
    "caret-circle-right",
    "caret-circle-up",
    "caret-circle-up-down",
    "caret-double-down",
    "caret-double-left",
    "caret-double-right",
    "caret-double-up",
    "caret-down",
    "caret-left",
    "caret-line-down",
    "caret-line-left",
    "caret-line-right",
    "caret-line-up",
    "caret-right",
    "caret-up",
    "caret-up-down",
    "carrot",
    "cash-register",
    "cassette-tape",
    "castle-turret",
    "cat",
    "cell-signal-full",
    "cell-signal-high",
    "cell-signal-low",
    "cell-signal-medium",
    "cell-signal-none",
    "cell-signal-slash",
    "cell-signal-x",
    "cell-tower",
    "certificate",
    "chair",
    "chalkboard",
    "chalkboard-simple",
    "chalkboard-teacher",
    "champagne",
    "charging-station",
    "chart-bar",
    "chart-bar-horizontal",
    "chart-donut",
    "chart-line",
    "chart-line-down",
    "chart-line-up",
    "chart-pie",
    "chart-pie-slice",
    "chart-polar",
    "chart-scatter",
    "chat",
    "chat-centered",
    "chat-centered-dots",
    "chat-centered-slash",
    "chat-centered-text",
    "chat-circle",
    "chat-circle-dots",
    "chat-circle-slash",
    "chat-circle-text",
    "chat-dots",
    "chat-slash",
    "chat-teardrop",
    "chat-teardrop-dots",
    "chat-teardrop-slash",
    "chat-teardrop-text",
    "chat-text",
    "chats",
    "chats-circle",
    "chats-teardrop",
    "check",
    "check-circle",
    "check-fat",
    "check-square",
    "check-square-offset",
    "checkerboard",
    "checks",
    "cheers",
    "cheese",
    "chef-hat",
    "cherries",
    "church",
    "cigarette",
    "cigarette-slash",
    "circle",
    "circle-dashed",
    "circle-half",
    "circle-half-tilt",
    "circle-notch",
    "circles-four",
    "circles-three",
    "circles-three-plus",
    "circuitry",
    "city",
    "clipboard",
    "clipboard-text",
    "clock",
    "clock-afternoon",
    "clock-clockwise",
    "clock-countdown",
    "clock-counter-clockwise",
    "clock-user",
    "closed-captioning",
    "cloud",
    "cloud-arrow-down",
    "cloud-arrow-up",
    "cloud-check",
    "cloud-fog",
    "cloud-lightning",
    "cloud-moon",
    "cloud-rain",
    "cloud-slash",
    "cloud-snow",
    "cloud-sun",
    "cloud-warning",
    "cloud-x",
    "clover",
    "club",
    "coat-hanger",
    "code",
    "code-block",
    "code-simple",
    "coffee",
    "coffee-bean",
    "coin",
    "coin-vertical",
    "coins",
    "columns",
    "columns-plus-left",
    "columns-plus-right",
    "command",
    "compass",
    "compass-rose",
    "compass-tool",
    "computer-tower",
    "confetti",
    "contactless-payment",
    "control",
    "cookie",
    "cooking-pot",
    "copy",
    "copy-simple",
    "copyleft",
    "copyright",
    "corners-in",
    "corners-out",
    "couch",
    "court-basketball",
    "cow",
    "cowboy-hat",
    "cpu",
    "crane",
    "crane-tower",
    "credit-card",
    "cricket",
    "crop",
    "cross",
    "crosshair",
    "crosshair-simple",
    "crown",
    "crown-cross",
    "crown-simple",
    "cube",
    "cube-focus",
    "cube-transparent",
    "currency-btc",
    "currency-circle-dollar",
    "currency-cny",
    "currency-dollar",
    "currency-dollar-simple",
    "currency-eth",
    "currency-eur",
    "currency-gbp",
    "currency-inr",
    "currency-jpy",
    "currency-krw",
    "currency-kzt",
    "currency-ngn",
    "currency-rub",
    "cursor",
    "cursor-click",
    "cursor-text",
    "cylinder",
    "database",
    "desk",
    "desktop",
    "desktop-tower",
    "detective",
    "device-mobile",
    "device-mobile-camera",
    "device-mobile-slash",
    "device-mobile-speaker",
    "device-rotate",
    "device-tablet",
    "device-tablet-camera",
    "device-tablet-speaker",
    "devices",
    "diamond",
    "diamonds-four",
    "dice-five",
    "dice-four",
    "dice-one",
    "dice-six",
    "dice-three",
    "dice-two",
    "disc",
    "disco-ball",
    "divide",
    "dna",
    "dog",
    "door",
    "door-open",
    "dot",
    "dot-outline",
    "dots-nine",
    "dots-six",
    "dots-six-vertical",
    "dots-three",
    "dots-three-circle",
    "dots-three-circle-vertical",
    "dots-three-outline",
    "dots-three-outline-vertical",
    "dots-three-vertical",
    "download",
    "download-simple",
    "dress",
    "dresser",
    "drone",
    "drop",
    "drop-half",
    "drop-half-bottom",
    "drop-simple",
    "drop-slash",
    "ear",
    "ear-slash",
    "egg",
    "egg-crack",
    "eject",
    "eject-simple",
    "elevator",
    "empty",
    "engine",
    "envelope",
    "envelope-open",
    "envelope-simple",
    "envelope-simple-open",
    "equalizer",
    "equals",
    "eraser",
    "escalator-down",
    "escalator-up",
    "exam",
    "exclamation-mark",
    "exclude",
    "exclude-square",
    "export",
    "eye",
    "eye-closed",
    "eye-slash",
    "eyedropper",
    "eyedropper-sample",
    "eyeglasses",
    "eyes",
    "face-mask",
    "factory",
    "faders",
    "faders-horizontal",
    "fallout-shelter",
    "fan",
    "farm",
    "fast-forward",
    "fast-forward-circle",
    "feather",
    "file",
    "file-archive",
    "file-arrow-down",
    "file-arrow-up",
    "file-audio",
    "file-c",
    "file-c-sharp",
    "file-cloud",
    "file-code",
    "file-cpp",
    "file-css",
    "file-csv",
    "file-dashed",
    "file-doc",
    "file-html",
    "file-image",
    "file-ini",
    "file-jpg",
    "file-js",
    "file-jsx",
    "file-lock",
    "file-magnifying-glass",
    "file-md",
    "file-minus",
    "file-pdf",
    "file-plus",
    "file-png",
    "file-ppt",
    "file-py",
    "file-rs",
    "file-sql",
    "file-svg",
    "file-text",
    "file-ts",
    "file-tsx",
    "file-txt",
    "file-video",
    "file-vue",
    "file-x",
    "file-xls",
    "file-zip",
    "files",
    "film-reel",
    "film-script",
    "film-slate",
    "film-strip",
    "fingerprint",
    "fingerprint-simple",
    "finn-the-human",
    "fire",
    "fire-extinguisher",
    "fire-simple",
    "fire-truck",
    "first-aid",
    "first-aid-kit",
    "fish",
    "fish-simple",
    "flag",
    "flag-banner",
    "flag-banner-fold",
    "flag-checkered",
    "flag-pennant",
    "flame",
    "flashlight",
    "flask",
    "flip-horizontal",
    "flip-vertical",
    "floppy-disk",
    "floppy-disk-back",
    "flow-arrow",
    "flower",
    "flower-lotus",
    "flower-tulip",
    "flying-saucer",
    "folder",
    "folder-dashed",
    "folder-lock",
    "folder-minus",
    "folder-open",
    "folder-plus",
    "folder-simple",
    "folder-simple-dashed",
    "folder-simple-lock",
    "folder-simple-minus",
    "folder-simple-plus",
    "folder-simple-star",
    "folder-simple-user",
    "folder-star",
    "folder-user",
    "folders",
    "football",
    "football-helmet",
    "footprints",
    "fork-knife",
    "four-k",
    "frame-corners",
    "function",
    "funnel",
    "funnel-simple",
    "funnel-simple-x",
    "funnel-x",
    "game-controller",
    "garage",
    "gas-can",
    "gas-pump",
    "gauge",
    "gavel",
    "gear",
    "gear-fine",
    "gear-six",
    "gender-female",
    "gender-intersex",
    "gender-male",
    "gender-neuter",
    "gender-nonbinary",
    "gender-transgender",
    "ghost",
    "gif",
    "gift",
    "git-branch",
    "git-commit",
    "git-diff",
    "git-fork",
    "git-merge",
    "git-pull-request",
    "github-accessibility",
    "github-accessibility-inset",
    "github-agent",
    "github-ai-model",
    "github-alert",
    "github-apps",
    "github-archive",
    "github-arrow-both",
    "github-arrow-down",
    "github-arrow-down-left",
    "github-arrow-down-right",
    "github-arrow-left",
    "github-arrow-right",
    "github-arrow-switch",
    "github-arrow-up",
    "github-arrow-up-left",
    "github-arrow-up-right",
    "github-beaker",
    "github-bell",
    "github-bell-slash",
    "github-blocked",
    "github-bold",
    "github-book",
    "github-book-locked",
    "github-bookmark",
    "github-bookmark-slash",
    "github-boolean-off",
    "github-boolean-on",
    "github-briefcase",
    "github-broadcast",
    "github-browser",
    "github-bug",
    "github-cache",
    "github-calendar",
    "github-chat",
    "github-chat-add",
    "github-chat-locked",
    "github-chat-question",
    "github-check",
    "github-check-agent",
    "github-check-circle",
    "github-checkbox",
    "github-checklist",
    "github-chevron-down",
    "github-chevron-left",
    "github-chevron-right",
    "github-chevron-up",
    "github-circle",
    "github-circle-slash",
    "github-clock",
    "github-cloud",
    "github-cloud-offline",
    "github-code",
    "github-code-badge",
    "github-code-of-conduct",
    "github-code-review",
    "github-code-square",
    "github-codescan",
    "github-codescan-checkmark",
    "github-codespaces",
    "github-columns",
    "github-command-palette",
    "github-comment",
    "github-comment-ai",
    "github-comment-discussion",
    "github-comment-locked",
    "github-compose",
    "github-container",
    "github-copy",
    "github-cpu",
    "github-credit-card",
    "github-cross-reference",
    "github-crosshairs",
    "github-cursor",
    "github-dash",
    "github-dashboard",
    "github-database",
    "github-dependabot",
    "github-desktop-download",
    "github-device-camera",
    "github-device-camera-video",
    "github-device-desktop",
    "github-device-mobile",
    "github-devices",
    "github-diamond",
    "github-dice",
    "github-diff",
    "github-diff-added",
    "github-diff-ignored",
    "github-diff-modified",
    "github-diff-removed",
    "github-diff-renamed",
    "github-discussion-closed",
    "github-discussion-duplicate",
    "github-discussion-outdated",
    "github-dot",
    "github-download",
    "github-duplicate",
    "github-ellipsis",
    "github-exclamation",
    "github-eye",
    "github-eye-closed",
    "github-feed-discussion",
    "github-feed-forked",
    "github-feed-heart",
    "github-feed-issue-closed",
    "github-feed-issue-draft",
    "github-feed-issue-open",
    "github-feed-issue-reopen",
    "github-feed-merged",
    "github-feed-person",
    "github-feed-plus",
    "github-feed-public",
    "github-feed-pull-request-closed",
    "github-feed-pull-request-draft",
    "github-feed-pull-request-open",
    "github-feed-repo",
    "github-feed-rocket",
    "github-feed-star",
    "github-feed-tag",
    "github-feed-trophy",
    "github-file",
    "github-file-added",
    "github-file-badge",
    "github-file-binary",
    "github-file-check",
    "github-file-code",
    "github-file-diff",
    "github-file-directory",
    "github-file-directory-open-fill",
    "github-file-directory-symlink",
    "github-file-media",
    "github-file-moved",
    "github-file-removed",
    "github-file-submodule",
    "github-file-symlink-file",
    "github-file-zip",
    "github-filter",
    "github-filter-remove",
    "github-fiscal-host",
    "github-flag",
    "github-flame",
    "github-flowchart",
    "github-focus-center",
    "github-fold",
    "github-fold-down",
    "github-fold-up",
    "github-gear",
    "github-gift",
    "github-git-branch",
    "github-git-branch-check",
    "github-git-closed-agent",
    "github-git-commit",
    "github-git-compare",
    "github-git-draft-agent",
    "github-git-merge",
    "github-git-merge-agent",
    "github-git-merge-queue",
    "github-git-pull-request",
    "github-git-pull-request-agent",
    "github-git-pull-request-closed",
    "github-git-pull-request-draft",
    "github-git-pull-request-locked",
    "github-git-pull-request-unlisted",
    "github-git-que-merge-agent",
    "github-globe",
    "github-goal",
    "github-grabber",
    "github-graph",
    "github-graph-bar-horizontal",
    "github-graph-bar-vertical",
    "github-graph-stacked-area",
    "github-hash",
    "github-heading",
    "github-heart",
    "github-history",
    "github-home",
    "github-horizontal-rule",
    "github-hourglass",
    "github-hubot",
    "github-id-badge",
    "github-image",
    "github-inbox",
    "github-infinity",
    "github-info",
    "github-issue-closed",
    "github-issue-draft",
    "github-issue-locked",
    "github-issue-opened",
    "github-issue-relates-to",
    "github-issue-reopened",
    "github-issue-tracked-by",
    "github-issue-tracks",
    "github-italic",
    "github-iterations",
    "github-kebab-horizontal",
    "github-key",
    "github-key-asterisk",
    "github-law",
    "github-library",
    "github-light-bulb",
    "github-link",
    "github-link-external",
    "github-list-ordered",
    "github-list-unordered",
    "github-location",
    "github-lock",
    "github-log",
    "github-loop",
    "github-mail",
    "github-mark",
    "github-markdown",
    "github-maximize",
    "github-mcp",
    "github-megaphone",
    "github-mention",
    "github-meter",
    "github-milestone",
    "github-minimize",
    "github-mirror",
    "github-moon",
    "github-mortar-board",
    "github-move-to-bottom",
    "github-move-to-end",
    "github-move-to-start",
    "github-move-to-top",
    "github-multi-select",
    "github-mute",
    "github-no-entry",
    "github-node",
    "github-north-star",
    "github-note",
    "github-number",
    "github-organization",
    "github-package",
    "github-package-dependencies",
    "github-package-dependents",
    "github-paintbrush",
    "github-paper-airplane",
    "github-paperclip",
    "github-passkey-fill",
    "github-paste",
    "github-pause",
    "github-pencil",
    "github-pencil-ai",
    "github-people",
    "github-person",
    "github-person-add",
    "github-person-cursor",
    "github-pin",
    "github-pin-slash",
    "github-pivot-column",
    "github-play",
    "github-plug",
    "github-plus",
    "github-plus-circle",
    "github-project",
    "github-project-check",
    "github-project-roadmap",
    "github-project-symlink",
    "github-project-template",
    "github-pulse",
    "github-question",
    "github-question-bubble",
    "github-quote",
    "github-read",
    "github-redo",
    "github-rel-file-path",
    "github-release",
    "github-reply",
    "github-repo",
    "github-repo-clone",
    "github-repo-delete",
    "github-repo-deleted",
    "github-repo-forked",
    "github-repo-forked-locked",
    "github-repo-locked",
    "github-repo-pull",
    "github-repo-push",
    "github-repo-template",
    "github-report",
    "github-rocket",
    "github-rows",
    "github-rss",
    "github-ruby",
    "github-sandbox",
    "github-screen-full",
    "github-screen-normal",
    "github-search",
    "github-server",
    "github-share",
    "github-share-android",
    "github-shield",
    "github-shield-check",
    "github-shield-lock",
    "github-shield-slash",
    "github-shield-x",
    "github-sidebar-collapse",
    "github-sidebar-expand",
    "github-sign-in",
    "github-sign-out",
    "github-single-select",
    "github-skip",
    "github-sliders",
    "github-smiley",
    "github-smiley-frown",
    "github-smiley-frustrated",
    "github-smiley-grin",
    "github-smiley-neutral",
    "github-sort-asc",
    "github-sort-desc",
    "github-space",
    "github-spacing-large",
    "github-spacing-medium",
    "github-spacing-small",
    "github-sparkle",
    "github-sparkles-fill",
    "github-split-view",
    "github-sponsor-tiers",
    "github-square",
    "github-square-circle",
    "github-squirrel",
    "github-stack",
    "github-stack-add",
    "github-stack-check",
    "github-stack-remove",
    "github-stack-slash",
    "github-star",
    "github-stop",
    "github-stopwatch",
    "github-strikethrough",
    "github-sun",
    "github-sync",
    "github-tab",
    "github-tab-external",
    "github-table",
    "github-tag",
    "github-tasklist",
    "github-telescope",
    "github-terminal",
    "github-terminal-locked",
    "github-three-bars",
    "github-thumbsdown",
    "github-thumbsup",
    "github-tools",
    "github-tracked-by-closed-completed",
    "github-tracked-by-closed-not-planned",
    "github-trash",
    "github-triangle",
    "github-triangle-circle",
    "github-triangle-down",
    "github-triangle-left",
    "github-triangle-right",
    "github-triangle-up",
    "github-trophy",
    "github-typography",
    "github-undo",
    "github-unfold",
    "github-unlink",
    "github-unlock",
    "github-unmute",
    "github-unread",
    "github-unverified",
    "github-unwrap",
    "github-upload",
    "github-verified",
    "github-versions",
    "github-video",
    "github-view-files",
    "github-vscode",
    "github-wall",
    "github-webhook",
    "github-workflow",
    "github-workflow-ai",
    "github-wrap",
    "github-x",
    "github-x-circle",
    "github-zap",
    "github-zoom-in",
    "github-zoom-out",
    "globe",
    "globe-hemisphere-east",
    "globe-hemisphere-west",
    "globe-simple",
    "globe-simple-x",
    "globe-stand",
    "globe-x",
    "goggles",
    "golf",
    "gps",
    "gps-fix",
    "gps-slash",
    "gradient",
    "graduation-cap",
    "grains",
    "grains-slash",
    "graph",
    "graphics-card",
    "greater-than",
    "greater-than-or-equal",
    "grid-four",
    "grid-nine",
    "guitar",
    "hair-dryer",
    "hamburger",
    "hammer",
    "hand",
    "hand-arrow-down",
    "hand-arrow-up",
    "hand-coins",
    "hand-deposit",
    "hand-eye",
    "hand-fist",
    "hand-grabbing",
    "hand-heart",
    "hand-palm",
    "hand-peace",
    "hand-pointing",
    "hand-soap",
    "hand-swipe-left",
    "hand-swipe-right",
    "hand-tap",
    "hand-waving",
    "hand-withdraw",
    "handbag",
    "handbag-simple",
    "hands-clapping",
    "hands-praying",
    "handshake",
    "hard-drive",
    "hard-drives",
    "hard-hat",
    "hash",
    "hash-straight",
    "head-circuit",
    "headlights",
    "headphones",
    "headset",
    "heart",
    "heart-break",
    "heart-half",
    "heart-straight",
    "heart-straight-break",
    "heartbeat",
    "hexagon",
    "high-definition",
    "high-heel",
    "highlighter",
    "highlighter-circle",
    "hockey",
    "hoodie",
    "horse",
    "hospital",
    "hourglass",
    "hourglass-high",
    "hourglass-low",
    "hourglass-medium",
    "hourglass-simple",
    "hourglass-simple-high",
    "hourglass-simple-low",
    "hourglass-simple-medium",
    "house",
    "house-line",
    "house-simple",
    "hurricane",
    "ice-cream",
    "identification-badge",
    "identification-card",
    "image",
    "image-broken",
    "image-square",
    "images",
    "images-square",
    "infinity",
    "info",
    "intersect",
    "intersect-square",
    "intersect-three",
    "intersection",
    "invoice",
    "island",
    "jar",
    "jar-label",
    "jeep",
    "joystick",
    "kanban",
    "key",
    "key-return",
    "keyboard",
    "keyhole",
    "knife",
    "ladder",
    "ladder-simple",
    "lamp",
    "lamp-pendant",
    "laptop",
    "lasso",
    "layout",
    "leaf",
    "lectern",
    "lego",
    "lego-smiley",
    "less-than",
    "less-than-or-equal",
    "letter-circle-h",
    "letter-circle-p",
    "letter-circle-v",
    "lifebuoy",
    "lightbulb",
    "lightbulb-filament",
    "lighthouse",
    "lightning",
    "lightning-a",
    "lightning-slash",
    "line-segment",
    "line-segments",
    "line-vertical",
    "link",
    "link-break",
    "link-simple",
    "link-simple-break",
    "link-simple-horizontal",
    "link-simple-horizontal-break",
    "list",
    "list-bullets",
    "list-checks",
    "list-dashes",
    "list-heart",
    "list-magnifying-glass",
    "list-numbers",
    "list-plus",
    "list-star",
    "lock",
    "lock-key",
    "lock-key-open",
    "lock-laminated",
    "lock-laminated-open",
    "lock-open",
    "lock-simple",
    "lock-simple-open",
    "lockers",
    "log",
    "magic-wand",
    "magnet",
    "magnet-straight",
    "magnifying-glass",
    "magnifying-glass-minus",
    "magnifying-glass-plus",
    "mailbox",
    "map-pin",
    "map-pin-area",
    "map-pin-line",
    "map-pin-plus",
    "map-pin-simple",
    "map-pin-simple-area",
    "map-pin-simple-line",
    "map-trifold",
    "marker-circle",
    "martini",
    "mask-happy",
    "mask-sad",
    "math-operations",
    "medal",
    "medal-military",
    "megaphone",
    "megaphone-simple",
    "member-of",
    "memory",
    "meteor",
    "metronome",
    "microphone",
    "microphone-slash",
    "microphone-stage",
    "microscope",
    "minus",
    "minus-circle",
    "minus-square",
    "money",
    "money-wavy",
    "monitor",
    "monitor-arrow-up",
    "monitor-play",
    "moon",
    "moon-stars",
    "moped",
    "moped-front",
    "mosque",
    "motorcycle",
    "mountains",
    "mouse",
    "mouse-left-click",
    "mouse-middle-click",
    "mouse-right-click",
    "mouse-scroll",
    "mouse-simple",
    "music-note",
    "music-note-simple",
    "music-notes",
    "music-notes-minus",
    "music-notes-plus",
    "music-notes-simple",
    "navigation-arrow",
    "needle",
    "network",
    "network-slash",
    "network-x",
    "newspaper",
    "newspaper-clipping",
    "not-equals",
    "not-member-of",
    "not-subset-of",
    "not-superset-of",
    "notches",
    "note",
    "note-blank",
    "note-pencil",
    "notebook",
    "notepad",
    "notification",
    "nuclear-plant",
    "number-circle-eight",
    "number-circle-five",
    "number-circle-four",
    "number-circle-nine",
    "number-circle-one",
    "number-circle-seven",
    "number-circle-six",
    "number-circle-three",
    "number-circle-two",
    "number-circle-zero",
    "number-eight",
    "number-five",
    "number-four",
    "number-nine",
    "number-one",
    "number-seven",
    "number-six",
    "number-square-eight",
    "number-square-five",
    "number-square-four",
    "number-square-nine",
    "number-square-one",
    "number-square-seven",
    "number-square-six",
    "number-square-three",
    "number-square-two",
    "number-square-zero",
    "number-three",
    "number-two",
    "number-zero",
    "numpad",
    "nut",
    "octagon",
    "office-chair",
    "onigiri",
    "option",
    "orange",
    "orange-slice",
    "oven",
    "package",
    "paint-brush",
    "paint-brush-broad",
    "paint-brush-household",
    "paint-bucket",
    "paint-roller",
    "palette",
    "panorama",
    "pants",
    "paper-plane",
    "paper-plane-right",
    "paper-plane-tilt",
    "paperclip",
    "paperclip-horizontal",
    "parachute",
    "paragraph",
    "parallelogram",
    "park",
    "password",
    "path",
    "pause",
    "pause-circle",
    "paw-print",
    "peace",
    "pen",
    "pen-nib",
    "pen-nib-straight",
    "pencil",
    "pencil-circle",
    "pencil-line",
    "pencil-ruler",
    "pencil-simple",
    "pencil-simple-line",
    "pencil-simple-slash",
    "pencil-slash",
    "pentagon",
    "pentagram",
    "pepper",
    "percent",
    "person",
    "person-arms-spread",
    "person-simple",
    "person-simple-bike",
    "person-simple-circle",
    "person-simple-hike",
    "person-simple-run",
    "person-simple-ski",
    "person-simple-snowboard",
    "person-simple-swim",
    "person-simple-tai-chi",
    "person-simple-throw",
    "person-simple-walk",
    "perspective",
    "phone",
    "phone-call",
    "phone-disconnect",
    "phone-incoming",
    "phone-list",
    "phone-outgoing",
    "phone-pause",
    "phone-plus",
    "phone-slash",
    "phone-transfer",
    "phone-x",
    "pi",
    "piano-keys",
    "picnic-table",
    "picture-in-picture",
    "piggy-bank",
    "pill",
    "ping-pong",
    "pint-glass",
    "pinwheel",
    "pipe",
    "pipe-wrench",
    "pizza",
    "placeholder",
    "planet",
    "plant",
    "play",
    "play-circle",
    "play-pause",
    "playlist",
    "plug",
    "plug-charging",
    "plugs",
    "plugs-connected",
    "plus",
    "plus-circle",
    "plus-minus",
    "plus-square",
    "poker-chip",
    "police-car",
    "polygon",
    "popcorn",
    "popsicle",
    "potted-plant",
    "power",
    "prescription",
    "presentation",
    "presentation-chart",
    "printer",
    "prohibit",
    "prohibit-inset",
    "projector-screen",
    "projector-screen-chart",
    "pulse",
    "push-pin",
    "push-pin-simple",
    "push-pin-simple-slash",
    "push-pin-slash",
    "puzzle-piece",
    "qr-code",
    "question",
    "question-mark",
    "queue",
    "quotes",
    "rabbit",
    "racquet",
    "radical",
    "radio",
    "radio-button",
    "radioactive",
    "rainbow",
    "rainbow-cloud",
    "ranking",
    "receipt",
    "receipt-x",
    "record",
    "rectangle",
    "rectangle-dashed",
    "recycle",
    "repeat",
    "repeat-once",
    "resize",
    "rewind",
    "rewind-circle",
    "road-horizon",
    "robot",
    "rocket",
    "rocket-launch",
    "rows",
    "rows-plus-bottom",
    "rows-plus-top",
    "rss",
    "rss-simple",
    "rug",
    "ruler",
    "sailboat",
    "scales",
    "scan",
    "scan-smiley",
    "scissors",
    "scooter",
    "screencast",
    "screwdriver",
    "scribble",
    "scribble-loop",
    "scroll",
    "seal",
    "seal-check",
    "seal-percent",
    "seal-question",
    "seal-warning",
    "seat",
    "seatbelt",
    "security-camera",
    "selection",
    "selection-all",
    "selection-background",
    "selection-foreground",
    "selection-inverse",
    "selection-plus",
    "selection-slash",
    "shapes",
    "share",
    "share-fat",
    "share-network",
    "shield",
    "shield-check",
    "shield-checkered",
    "shield-chevron",
    "shield-plus",
    "shield-slash",
    "shield-star",
    "shield-warning",
    "shipping-container",
    "shirt-folded",
    "shooting-star",
    "shopping-bag",
    "shopping-bag-open",
    "shopping-cart",
    "shopping-cart-simple",
    "shovel",
    "shower",
    "shrimp",
    "shuffle",
    "shuffle-angular",
    "shuffle-simple",
    "sidebar",
    "sidebar-simple",
    "sigma",
    "sign-in",
    "sign-out",
    "signature",
    "signpost",
    "sim-card",
    "siren",
    "skip-back",
    "skip-back-circle",
    "skip-forward",
    "skip-forward-circle",
    "skull",
    "sliders",
    "sliders-horizontal",
    "slideshow",
    "smiley",
    "smiley-angry",
    "smiley-blank",
    "smiley-meh",
    "smiley-melting",
    "smiley-nervous",
    "smiley-sad",
    "smiley-sticker",
    "smiley-wink",
    "smiley-x-eyes",
    "sneaker",
    "sneaker-move",
    "snowflake",
    "soccer-ball",
    "sock",
    "solar-panel",
    "solar-roof",
    "sort-ascending",
    "sort-descending",
    "spade",
    "sparkle",
    "speaker-hifi",
    "speaker-high",
    "speaker-low",
    "speaker-none",
    "speaker-simple-high",
    "speaker-simple-low",
    "speaker-simple-none",
    "speaker-simple-slash",
    "speaker-simple-x",
    "speaker-slash",
    "speaker-x",
    "speedometer",
    "sphere",
    "spinner",
    "spinner-ball",
    "spinner-gap",
    "spiral",
    "split-horizontal",
    "split-vertical",
    "spray-bottle",
    "square",
    "square-half",
    "square-half-bottom",
    "square-split-horizontal",
    "square-split-vertical",
    "squares-four",
    "stack",
    "stack-minus",
    "stack-plus",
    "stack-simple",
    "stairs",
    "stamp",
    "standard-definition",
    "star",
    "star-and-crescent",
    "star-four",
    "star-half",
    "star-of-david",
    "steering-wheel",
    "steps",
    "stethoscope",
    "sticker",
    "stool",
    "stop",
    "stop-circle",
    "storefront",
    "strategy",
    "student",
    "subset-of",
    "subset-proper-of",
    "subtitles",
    "subtitles-slash",
    "subtract",
    "subtract-square",
    "subway",
    "suitcase",
    "suitcase-rolling",
    "suitcase-simple",
    "sun",
    "sun-dim",
    "sun-horizon",
    "sunglasses",
    "superset-of",
    "superset-proper-of",
    "swap",
    "swatches",
    "swimming-pool",
    "sword",
    "synagogue",
    "syringe",
    "t-shirt",
    "table",
    "tabs",
    "tag",
    "tag-chevron",
    "tag-simple",
    "target",
    "taxi",
    "tea-bag",
    "television",
    "television-simple",
    "tennis-ball",
    "tent",
    "terminal",
    "terminal-window",
    "test-tube",
    "text-a-underline",
    "text-aa",
    "text-align-center",
    "text-align-justify",
    "text-align-left",
    "text-align-right",
    "text-b",
    "text-columns",
    "text-h",
    "text-h-five",
    "text-h-four",
    "text-h-one",
    "text-h-six",
    "text-h-three",
    "text-h-two",
    "text-indent",
    "text-italic",
    "text-outdent",
    "text-strikethrough",
    "text-subscript",
    "text-superscript",
    "text-t",
    "text-t-slash",
    "text-underline",
    "textbox",
    "thermometer",
    "thermometer-cold",
    "thermometer-hot",
    "thermometer-simple",
    "three-d",
    "thumbs-down",
    "thumbs-up",
    "ticket",
    "tilde",
    "timer",
    "tip-jar",
    "tipi",
    "tire",
    "toggle-left",
    "toggle-right",
    "toilet",
    "toilet-paper",
    "toolbox",
    "tooth",
    "tornado",
    "tote",
    "tote-simple",
    "towel",
    "tractor",
    "trademark",
    "trademark-registered",
    "traffic-cone",
    "traffic-sign",
    "traffic-signal",
    "train",
    "train-regional",
    "train-simple",
    "tram",
    "translate",
    "trash",
    "trash-simple",
    "tray",
    "tray-arrow-down",
    "tray-arrow-up",
    "treasure-chest",
    "tree",
    "tree-evergreen",
    "tree-palm",
    "tree-structure",
    "tree-view",
    "trend-down",
    "trend-up",
    "triangle",
    "triangle-dashed",
    "trolley",
    "trolley-suitcase",
    "trophy",
    "truck",
    "truck-trailer",
    "umbrella",
    "umbrella-simple",
    "union",
    "unite",
    "unite-square",
    "upload",
    "upload-simple",
    "usb",
    "user",
    "user-check",
    "user-circle",
    "user-circle-check",
    "user-circle-dashed",
    "user-circle-gear",
    "user-circle-minus",
    "user-circle-plus",
    "user-focus",
    "user-gear",
    "user-list",
    "user-minus",
    "user-plus",
    "user-rectangle",
    "user-sound",
    "user-square",
    "user-switch",
    "users",
    "users-four",
    "users-three",
    "van",
    "vault",
    "vector-three",
    "vector-two",
    "vibrate",
    "video",
    "video-camera",
    "video-camera-slash",
    "video-conference",
    "vignette",
    "vinyl-record",
    "virtual-reality",
    "virus",
    "visor",
    "voicemail",
    "volleyball",
    "wall",
    "wallet",
    "warehouse",
    "warning",
    "warning-circle",
    "warning-diamond",
    "warning-octagon",
    "washing-machine",
    "watch",
    "wave-sawtooth",
    "wave-sine",
    "wave-square",
    "wave-triangle",
    "waveform",
    "waveform-slash",
    "waves",
    "webcam",
    "webcam-slash",
    "wheelchair",
    "wheelchair-motion",
    "wifi-high",
    "wifi-low",
    "wifi-medium",
    "wifi-none",
    "wifi-slash",
    "wifi-x",
    "wind",
    "windmill",
    "wine",
    "wrench",
    "x",
    "x-circle",
    "x-square",
    "yarn",
    "yin-yang",
];
