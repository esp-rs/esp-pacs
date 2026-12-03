#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - BR/EDR control register"]
    #[inline(always)]
    pub const fn btcntl(self) -> BTCNTL {
        unsafe { <BTCNTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - BR/EDR peripheral version"]
    #[inline(always)]
    pub const fn btversion(self) -> BTVERSION {
        unsafe { <BTVERSION>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x0c - BR/EDR interrupt control register"]
    #[inline(always)]
    pub const fn btintcntl(self) -> BTINTCNTL {
        unsafe { <BTINTCNTL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - BR/EDR interrupt status register"]
    #[inline(always)]
    pub const fn btintstat(self) -> BTINTSTAT {
        unsafe { <BTINTSTAT>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - BR/EDR interrupt raw status register"]
    #[inline(always)]
    pub const fn btintrawstat(self) -> BTINTRAWSTAT {
        unsafe { <BTINTRAWSTAT>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - BR/EDR interrupt acknowledgement register"]
    #[inline(always)]
    pub const fn btintack(self) -> BTINTACK {
        unsafe { <BTINTACK>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x200 - BLE control register"]
    #[inline(always)]
    pub const fn blecntl(self) -> BLECNTL {
        unsafe { <BLECNTL>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - BLE peripheral version"]
    #[inline(always)]
    pub const fn bleversion(self) -> BLEVERSION {
        unsafe { <BLEVERSION>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - BLE configuration register"]
    #[inline(always)]
    pub const fn bleconf(self) -> BLECONF {
        unsafe { <BLECONF>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - BLE interrupt controller register"]
    #[inline(always)]
    pub const fn bleintcntl(self) -> BLEINTCNTL {
        unsafe { <BLEINTCNTL>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - BLE interrupt status register"]
    #[inline(always)]
    pub const fn bleintstat(self) -> BLEINTSTAT {
        unsafe { <BLEINTSTAT>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - BLE interrupt raw status register"]
    #[inline(always)]
    pub const fn bleintrawstat(self) -> BLEINTRAWSTAT {
        unsafe { <BLEINTRAWSTAT>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - BLE interrupt acknowledgement register"]
    #[inline(always)]
    pub const fn bleintack(self) -> BLEINTACK {
        unsafe { <BLEINTACK>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - Base time reference counter"]
    #[inline(always)]
    pub const fn blebasetimecnt(self) -> BLEBASETIMECNT {
        unsafe { <BLEBASETIMECNT>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - Fine time reference counter"]
    #[inline(always)]
    pub const fn blefinetimecnt(self) -> BLEFINETIMECNT {
        unsafe { <BLEFINETIMECNT>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x224 - BLE device address LSB register"]
    #[inline(always)]
    pub const fn blebdaddrl(self) -> BLEBDADDRL {
        unsafe { <BLEBDADDRL>::from_ptr(self.ptr.wrapping_add(548).cast()) }
    }
    #[doc = "0x228 - BLE device address MSB register"]
    #[inline(always)]
    pub const fn blebdaddru(self) -> BLEBDADDRU {
        unsafe { <BLEBDADDRU>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - BLE RX descriptor pointer for the receive buffer chained list"]
    #[inline(always)]
    pub const fn blecurrentrxdescptr(self) -> BLECURRENTRXDESCPTR {
        unsafe { <BLECURRENTRXDESCPTR>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x250 - Diagnostics control register"]
    #[inline(always)]
    pub const fn blediagcntl(self) -> BLEDIAGCNTL {
        unsafe { <BLEDIAGCNTL>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - Diagnostics status register"]
    #[inline(always)]
    pub const fn blediagstat(self) -> BLEDIAGSTAT {
        unsafe { <BLEDIAGSTAT>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x260 - Error type status register"]
    #[inline(always)]
    pub const fn bleerrortypestat(self) -> BLEERRORTYPESTAT {
        unsafe { <BLEERRORTYPESTAT>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x270 - Radio interface control register 0"]
    #[inline(always)]
    pub const fn bleradiocntl0(self) -> BLERADIOCNTL0 {
        unsafe { <BLERADIOCNTL0>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - Radio interface control register 1"]
    #[inline(always)]
    pub const fn bleradiocntl1(self) -> BLERADIOCNTL1 {
        unsafe { <BLERADIOCNTL1>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
    #[doc = "0x280 - RX/TX power up/down phase register"]
    #[inline(always)]
    pub const fn bleradiopwrupdn(self) -> BLERADIOPWRUPDN {
        unsafe { <BLERADIOPWRUPDN>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x290 - Advertising Channel Map"]
    #[inline(always)]
    pub const fn bleadvchmap(self) -> BLEADVCHMAP {
        unsafe { <BLEADVCHMAP>::from_ptr(self.ptr.wrapping_add(656).cast()) }
    }
    #[doc = "0x2a0 - Advertising Packet Interval"]
    #[inline(always)]
    pub const fn bleadvtim(self) -> BLEADVTIM {
        unsafe { <BLEADVTIM>::from_ptr(self.ptr.wrapping_add(672).cast()) }
    }
    #[doc = "0x2b0 - Pointer to public devices whitelist"]
    #[inline(always)]
    pub const fn blewlpubaddrptr(self) -> BLEWLPUBADDRPTR {
        unsafe { <BLEWLPUBADDRPTR>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - Pointer to private devices whitelist"]
    #[inline(always)]
    pub const fn blewlprivaddrptr(self) -> BLEWLPRIVADDRPTR {
        unsafe { <BLEWLPRIVADDRPTR>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2b8 - Number of devices in whitelist"]
    #[inline(always)]
    pub const fn blewlnbdev(self) -> BLEWLNBDEV {
        unsafe { <BLEWLNBDEV>::from_ptr(self.ptr.wrapping_add(696).cast()) }
    }
    #[doc = "0x2c0 - AES encryption control register"]
    #[inline(always)]
    pub const fn bleaescntl(self) -> BLEAESCNTL {
        unsafe { <BLEAESCNTL>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - AES key\\[31:0\\]"]
    #[inline(always)]
    pub const fn bleaeskey0(self) -> BLEAESKEY0 {
        unsafe { <BLEAESKEY0>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - AES key\\[63:32\\]"]
    #[inline(always)]
    pub const fn bleaeskey1(self) -> BLEAESKEY1 {
        unsafe { <BLEAESKEY1>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2cc - AES key\\[95:64\\]"]
    #[inline(always)]
    pub const fn bleaeskey2(self) -> BLEAESKEY2 {
        unsafe { <BLEAESKEY2>::from_ptr(self.ptr.wrapping_add(716).cast()) }
    }
    #[doc = "0x2d0 - AES key\\[127:96\\]"]
    #[inline(always)]
    pub const fn bleaeskey3(self) -> BLEAESKEY3 {
        unsafe { <BLEAESKEY3>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d4 - Pointer to the block to encrypt/decrypt with AES"]
    #[inline(always)]
    pub const fn bleaesptr(self) -> BLEAESPTR {
        unsafe { <BLEAESPTR>::from_ptr(self.ptr.wrapping_add(724).cast()) }
    }
    #[doc = "0x2e0 - Test Mode control register"]
    #[inline(always)]
    pub const fn blerftestcntl(self) -> BLERFTESTCNTL {
        unsafe { <BLERFTESTCNTL>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x2e4 - Number of valid packets transmited during Test"]
    #[inline(always)]
    pub const fn blerftesttxstat(self) -> BLERFTESTTXSTAT {
        unsafe { <BLERFTESTTXSTAT>::from_ptr(self.ptr.wrapping_add(740).cast()) }
    }
    #[doc = "0x2e8 - Number of valid packets received during Test"]
    #[inline(always)]
    pub const fn blerftestrxstat(self) -> BLERFTESTRXSTAT {
        unsafe { <BLERFTESTRXSTAT>::from_ptr(self.ptr.wrapping_add(744).cast()) }
    }
    #[doc = "0x2f0 - Pre-Fecth mechanism control"]
    #[inline(always)]
    pub const fn bletimgencntl(self) -> BLETIMGENCNTL {
        unsafe { <BLETIMGENCNTL>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x300 - Interface Coexistance Control"]
    #[inline(always)]
    pub const fn blecoexifcntl0(self) -> BLECOEXIFCNTL0 {
        unsafe { <BLECOEXIFCNTL0>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x320 - Resolve Address List pointer"]
    #[inline(always)]
    pub const fn bleralptr(self) -> BLERALPTR {
        unsafe { <BLERALPTR>::from_ptr(self.ptr.wrapping_add(800).cast()) }
    }
    #[doc = "0x324 - Number of devices in Resolve Address List"]
    #[inline(always)]
    pub const fn bleralnbdev(self) -> BLERALNBDEV {
        unsafe { <BLERALNBDEV>::from_ptr(self.ptr.wrapping_add(804).cast()) }
    }
}
#[doc = "BR/EDR control register\n\nRead-write, reset value `0`. Fields: [`R`](btcntl::R), [`W`](btcntl::W)."]
pub type BTCNTL = crate::Reg<btcntl::BTCNTL_SPEC>;
#[doc = "BR/EDR control register"]
pub mod btcntl;
#[doc = "BR/EDR peripheral version\n\nRead-write, reset value `0`. Fields: [`R`](btversion::R), [`W`](btversion::W)."]
pub type BTVERSION = crate::Reg<btversion::BTVERSION_SPEC>;
#[doc = "BR/EDR peripheral version"]
pub mod btversion;
#[doc = "BR/EDR interrupt control register\n\nRead-write, reset value `0`. Fields: [`R`](btintcntl::R), [`W`](btintcntl::W)."]
pub type BTINTCNTL = crate::Reg<btintcntl::BTINTCNTL_SPEC>;
#[doc = "BR/EDR interrupt control register"]
pub mod btintcntl;
#[doc = "BR/EDR interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](btintstat::R), [`W`](btintstat::W)."]
pub type BTINTSTAT = crate::Reg<btintstat::BTINTSTAT_SPEC>;
#[doc = "BR/EDR interrupt status register"]
pub mod btintstat;
#[doc = "BR/EDR interrupt raw status register\n\nRead-write, reset value `0`. Fields: [`R`](btintrawstat::R), [`W`](btintrawstat::W)."]
pub type BTINTRAWSTAT = crate::Reg<btintrawstat::BTINTRAWSTAT_SPEC>;
#[doc = "BR/EDR interrupt raw status register"]
pub mod btintrawstat;
#[doc = "BR/EDR interrupt acknowledgement register\n\nRead-write, reset value `0`. Fields: [`R`](btintack::R), [`W`](btintack::W)."]
pub type BTINTACK = crate::Reg<btintack::BTINTACK_SPEC>;
#[doc = "BR/EDR interrupt acknowledgement register"]
pub mod btintack;
#[doc = "BLE control register\n\nRead-write, reset value `0`. Fields: [`R`](blecntl::R), [`W`](blecntl::W)."]
pub type BLECNTL = crate::Reg<blecntl::BLECNTL_SPEC>;
#[doc = "BLE control register"]
pub mod blecntl;
#[doc = "BLE peripheral version\n\nRead-write, reset value `0`. Fields: [`R`](bleversion::R), [`W`](bleversion::W)."]
pub type BLEVERSION = crate::Reg<bleversion::BLEVERSION_SPEC>;
#[doc = "BLE peripheral version"]
pub mod bleversion;
#[doc = "BLE configuration register\n\nRead-write, reset value `0`. Fields: [`R`](bleconf::R), [`W`](bleconf::W)."]
pub type BLECONF = crate::Reg<bleconf::BLECONF_SPEC>;
#[doc = "BLE configuration register"]
pub mod bleconf;
#[doc = "BLE interrupt controller register\n\nRead-write, reset value `0`. Fields: [`R`](bleintcntl::R), [`W`](bleintcntl::W)."]
pub type BLEINTCNTL = crate::Reg<bleintcntl::BLEINTCNTL_SPEC>;
#[doc = "BLE interrupt controller register"]
pub mod bleintcntl;
#[doc = "BLE interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](bleintstat::R), [`W`](bleintstat::W)."]
pub type BLEINTSTAT = crate::Reg<bleintstat::BLEINTSTAT_SPEC>;
#[doc = "BLE interrupt status register"]
pub mod bleintstat;
#[doc = "BLE interrupt raw status register\n\nRead-write, reset value `0`. Fields: [`R`](bleintrawstat::R), [`W`](bleintrawstat::W)."]
pub type BLEINTRAWSTAT = crate::Reg<bleintrawstat::BLEINTRAWSTAT_SPEC>;
#[doc = "BLE interrupt raw status register"]
pub mod bleintrawstat;
#[doc = "BLE interrupt acknowledgement register\n\nRead-write, reset value `0`. Fields: [`R`](bleintack::R), [`W`](bleintack::W)."]
pub type BLEINTACK = crate::Reg<bleintack::BLEINTACK_SPEC>;
#[doc = "BLE interrupt acknowledgement register"]
pub mod bleintack;
#[doc = "Base time reference counter\n\nRead-write, reset value `0`. Fields: [`R`](blebasetimecnt::R), [`W`](blebasetimecnt::W)."]
pub type BLEBASETIMECNT = crate::Reg<blebasetimecnt::BLEBASETIMECNT_SPEC>;
#[doc = "Base time reference counter"]
pub mod blebasetimecnt;
#[doc = "Fine time reference counter\n\nRead-write, reset value `0`. Fields: [`R`](blefinetimecnt::R), [`W`](blefinetimecnt::W)."]
pub type BLEFINETIMECNT = crate::Reg<blefinetimecnt::BLEFINETIMECNT_SPEC>;
#[doc = "Fine time reference counter"]
pub mod blefinetimecnt;
#[doc = "BLE device address LSB register\n\nRead-write, reset value `0`. Fields: [`R`](blebdaddrl::R), [`W`](blebdaddrl::W)."]
pub type BLEBDADDRL = crate::Reg<blebdaddrl::BLEBDADDRL_SPEC>;
#[doc = "BLE device address LSB register"]
pub mod blebdaddrl;
#[doc = "BLE device address MSB register\n\nRead-write, reset value `0`. Fields: [`R`](blebdaddru::R), [`W`](blebdaddru::W)."]
pub type BLEBDADDRU = crate::Reg<blebdaddru::BLEBDADDRU_SPEC>;
#[doc = "BLE device address MSB register"]
pub mod blebdaddru;
#[doc = "BLE RX descriptor pointer for the receive buffer chained list\n\nRead-write, reset value `0`. Fields: [`R`](blecurrentrxdescptr::R), [`W`](blecurrentrxdescptr::W)."]
pub type BLECURRENTRXDESCPTR = crate::Reg<blecurrentrxdescptr::BLECURRENTRXDESCPTR_SPEC>;
#[doc = "BLE RX descriptor pointer for the receive buffer chained list"]
pub mod blecurrentrxdescptr;
#[doc = "Diagnostics control register\n\nRead-write, reset value `0`. Fields: [`R`](blediagcntl::R), [`W`](blediagcntl::W)."]
pub type BLEDIAGCNTL = crate::Reg<blediagcntl::BLEDIAGCNTL_SPEC>;
#[doc = "Diagnostics control register"]
pub mod blediagcntl;
#[doc = "Diagnostics status register\n\nRead-write, reset value `0`. Fields: [`R`](blediagstat::R), [`W`](blediagstat::W)."]
pub type BLEDIAGSTAT = crate::Reg<blediagstat::BLEDIAGSTAT_SPEC>;
#[doc = "Diagnostics status register"]
pub mod blediagstat;
#[doc = "Error type status register\n\nRead-write, reset value `0`. Fields: [`R`](bleerrortypestat::R), [`W`](bleerrortypestat::W)."]
pub type BLEERRORTYPESTAT = crate::Reg<bleerrortypestat::BLEERRORTYPESTAT_SPEC>;
#[doc = "Error type status register"]
pub mod bleerrortypestat;
#[doc = "Radio interface control register 0\n\nRead-write, reset value `0`. Fields: [`R`](bleradiocntl0::R), [`W`](bleradiocntl0::W)."]
pub type BLERADIOCNTL0 = crate::Reg<bleradiocntl0::BLERADIOCNTL0_SPEC>;
#[doc = "Radio interface control register 0"]
pub mod bleradiocntl0;
#[doc = "Radio interface control register 1\n\nRead-write, reset value `0`. Fields: [`R`](bleradiocntl1::R), [`W`](bleradiocntl1::W)."]
pub type BLERADIOCNTL1 = crate::Reg<bleradiocntl1::BLERADIOCNTL1_SPEC>;
#[doc = "Radio interface control register 1"]
pub mod bleradiocntl1;
#[doc = "RX/TX power up/down phase register\n\nRead-write, reset value `0`. Fields: [`R`](bleradiopwrupdn::R), [`W`](bleradiopwrupdn::W)."]
pub type BLERADIOPWRUPDN = crate::Reg<bleradiopwrupdn::BLERADIOPWRUPDN_SPEC>;
#[doc = "RX/TX power up/down phase register"]
pub mod bleradiopwrupdn;
#[doc = "Advertising Channel Map\n\nRead-write, reset value `0`. Fields: [`R`](bleadvchmap::R), [`W`](bleadvchmap::W)."]
pub type BLEADVCHMAP = crate::Reg<bleadvchmap::BLEADVCHMAP_SPEC>;
#[doc = "Advertising Channel Map"]
pub mod bleadvchmap;
#[doc = "Advertising Packet Interval\n\nRead-write, reset value `0`. Fields: [`R`](bleadvtim::R), [`W`](bleadvtim::W)."]
pub type BLEADVTIM = crate::Reg<bleadvtim::BLEADVTIM_SPEC>;
#[doc = "Advertising Packet Interval"]
pub mod bleadvtim;
#[doc = "Pointer to public devices whitelist\n\nRead-write, reset value `0`. Fields: [`R`](blewlpubaddrptr::R), [`W`](blewlpubaddrptr::W)."]
pub type BLEWLPUBADDRPTR = crate::Reg<blewlpubaddrptr::BLEWLPUBADDRPTR_SPEC>;
#[doc = "Pointer to public devices whitelist"]
pub mod blewlpubaddrptr;
#[doc = "Pointer to private devices whitelist\n\nRead-write, reset value `0`. Fields: [`R`](blewlprivaddrptr::R), [`W`](blewlprivaddrptr::W)."]
pub type BLEWLPRIVADDRPTR = crate::Reg<blewlprivaddrptr::BLEWLPRIVADDRPTR_SPEC>;
#[doc = "Pointer to private devices whitelist"]
pub mod blewlprivaddrptr;
#[doc = "Number of devices in whitelist\n\nRead-write, reset value `0`. Fields: [`R`](blewlnbdev::R), [`W`](blewlnbdev::W)."]
pub type BLEWLNBDEV = crate::Reg<blewlnbdev::BLEWLNBDEV_SPEC>;
#[doc = "Number of devices in whitelist"]
pub mod blewlnbdev;
#[doc = "AES encryption control register\n\nRead-write, reset value `0`. Fields: [`R`](bleaescntl::R), [`W`](bleaescntl::W)."]
pub type BLEAESCNTL = crate::Reg<bleaescntl::BLEAESCNTL_SPEC>;
#[doc = "AES encryption control register"]
pub mod bleaescntl;
#[doc = "AES key\\[31:0\\]\n\nRead-write, reset value `0`. Fields: [`R`](bleaeskey0::R), [`W`](bleaeskey0::W)."]
pub type BLEAESKEY0 = crate::Reg<bleaeskey0::BLEAESKEY0_SPEC>;
#[doc = "AES key\\[31:0\\]"]
pub mod bleaeskey0;
#[doc = "AES key\\[63:32\\]\n\nRead-write, reset value `0`. Fields: [`R`](bleaeskey1::R), [`W`](bleaeskey1::W)."]
pub type BLEAESKEY1 = crate::Reg<bleaeskey1::BLEAESKEY1_SPEC>;
#[doc = "AES key\\[63:32\\]"]
pub mod bleaeskey1;
#[doc = "AES key\\[95:64\\]\n\nRead-write, reset value `0`. Fields: [`R`](bleaeskey2::R), [`W`](bleaeskey2::W)."]
pub type BLEAESKEY2 = crate::Reg<bleaeskey2::BLEAESKEY2_SPEC>;
#[doc = "AES key\\[95:64\\]"]
pub mod bleaeskey2;
#[doc = "AES key\\[127:96\\]\n\nRead-write, reset value `0`. Fields: [`R`](bleaeskey3::R), [`W`](bleaeskey3::W)."]
pub type BLEAESKEY3 = crate::Reg<bleaeskey3::BLEAESKEY3_SPEC>;
#[doc = "AES key\\[127:96\\]"]
pub mod bleaeskey3;
#[doc = "Pointer to the block to encrypt/decrypt with AES\n\nRead-write, reset value `0`. Fields: [`R`](bleaesptr::R), [`W`](bleaesptr::W)."]
pub type BLEAESPTR = crate::Reg<bleaesptr::BLEAESPTR_SPEC>;
#[doc = "Pointer to the block to encrypt/decrypt with AES"]
pub mod bleaesptr;
#[doc = "Test Mode control register\n\nRead-write, reset value `0`. Fields: [`R`](blerftestcntl::R), [`W`](blerftestcntl::W)."]
pub type BLERFTESTCNTL = crate::Reg<blerftestcntl::BLERFTESTCNTL_SPEC>;
#[doc = "Test Mode control register"]
pub mod blerftestcntl;
#[doc = "Number of valid packets transmited during Test\n\nRead-write, reset value `0`. Fields: [`R`](blerftesttxstat::R), [`W`](blerftesttxstat::W)."]
pub type BLERFTESTTXSTAT = crate::Reg<blerftesttxstat::BLERFTESTTXSTAT_SPEC>;
#[doc = "Number of valid packets transmited during Test"]
pub mod blerftesttxstat;
#[doc = "Number of valid packets received during Test\n\nRead-write, reset value `0`. Fields: [`R`](blerftestrxstat::R), [`W`](blerftestrxstat::W)."]
pub type BLERFTESTRXSTAT = crate::Reg<blerftestrxstat::BLERFTESTRXSTAT_SPEC>;
#[doc = "Number of valid packets received during Test"]
pub mod blerftestrxstat;
#[doc = "Pre-Fecth mechanism control\n\nRead-write, reset value `0`. Fields: [`R`](bletimgencntl::R), [`W`](bletimgencntl::W)."]
pub type BLETIMGENCNTL = crate::Reg<bletimgencntl::BLETIMGENCNTL_SPEC>;
#[doc = "Pre-Fecth mechanism control"]
pub mod bletimgencntl;
#[doc = "Interface Coexistance Control\n\nRead-write, reset value `0`. Fields: [`R`](blecoexifcntl0::R), [`W`](blecoexifcntl0::W)."]
pub type BLECOEXIFCNTL0 = crate::Reg<blecoexifcntl0::BLECOEXIFCNTL0_SPEC>;
#[doc = "Interface Coexistance Control"]
pub mod blecoexifcntl0;
#[doc = "Resolve Address List pointer\n\nRead-write, reset value `0`. Fields: [`R`](bleralptr::R), [`W`](bleralptr::W)."]
pub type BLERALPTR = crate::Reg<bleralptr::BLERALPTR_SPEC>;
#[doc = "Resolve Address List pointer"]
pub mod bleralptr;
#[doc = "Number of devices in Resolve Address List\n\nRead-write, reset value `0`. Fields: [`R`](bleralnbdev::R), [`W`](bleralnbdev::W)."]
pub type BLERALNBDEV = crate::Reg<bleralnbdev::BLERALNBDEV_SPEC>;
#[doc = "Number of devices in Resolve Address List"]
pub mod bleralnbdev;
