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
    #[doc = "0x00 - Control register"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x08 - Clock divider configuration register"]
    #[inline(always)]
    pub const fn clkdiv(self) -> CLKDIV {
        unsafe { <CLKDIV>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Clock source selection register"]
    #[inline(always)]
    pub const fn clksrc(self) -> CLKSRC {
        unsafe { <CLKSRC>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Clock enable register"]
    #[inline(always)]
    pub const fn clkena(self) -> CLKENA {
        unsafe { <CLKENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Data and response timeout configuration register"]
    #[inline(always)]
    pub const fn tmout(self) -> TMOUT {
        unsafe { <TMOUT>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Card bus width configuration register"]
    #[inline(always)]
    pub const fn ctype(self) -> CTYPE {
        unsafe { <CTYPE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Card data block size configuration register"]
    #[inline(always)]
    pub const fn blksiz(self) -> BLKSIZ {
        unsafe { <BLKSIZ>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Data transfer length configuration register"]
    #[inline(always)]
    pub const fn bytcnt(self) -> BYTCNT {
        unsafe { <BYTCNT>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - SDIO interrupt mask register"]
    #[inline(always)]
    pub const fn intmask(self) -> INTMASK {
        unsafe { <INTMASK>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Command argument data register"]
    #[inline(always)]
    pub const fn cmdarg(self) -> CMDARG {
        unsafe { <CMDARG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Command and boot configuration register"]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Response data register"]
    #[inline(always)]
    pub const fn resp0(self) -> RESP0 {
        unsafe { <RESP0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Long response data register"]
    #[inline(always)]
    pub const fn resp1(self) -> RESP1 {
        unsafe { <RESP1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Long response data register"]
    #[inline(always)]
    pub const fn resp2(self) -> RESP2 {
        unsafe { <RESP2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Long response data register"]
    #[inline(always)]
    pub const fn resp3(self) -> RESP3 {
        unsafe { <RESP3>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Masked interrupt status register"]
    #[inline(always)]
    pub const fn mintsts(self) -> MINTSTS {
        unsafe { <MINTSTS>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Raw interrupt status register"]
    #[inline(always)]
    pub const fn rintsts(self) -> RINTSTS {
        unsafe { <RINTSTS>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - SD/MMC status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - FIFO configuration register"]
    #[inline(always)]
    pub const fn fifoth(self) -> FIFOTH {
        unsafe { <FIFOTH>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Card detect register"]
    #[inline(always)]
    pub const fn cdetect(self) -> CDETECT {
        unsafe { <CDETECT>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Card write protection (WP) status register"]
    #[inline(always)]
    pub const fn wrtprt(self) -> WRTPRT {
        unsafe { <WRTPRT>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x5c - Transferred byte count register"]
    #[inline(always)]
    pub const fn tcbcnt(self) -> TCBCNT {
        unsafe { <TCBCNT>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Transferred byte count register"]
    #[inline(always)]
    pub const fn tbbcnt(self) -> TBBCNT {
        unsafe { <TBBCNT>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Debounce filter time configuration register"]
    #[inline(always)]
    pub const fn debnce(self) -> DEBNCE {
        unsafe { <DEBNCE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - User ID (scratchpad) register"]
    #[inline(always)]
    pub const fn usrid(self) -> USRID {
        unsafe { <USRID>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Version ID (scratchpad) register"]
    #[inline(always)]
    pub const fn verid(self) -> VERID {
        unsafe { <VERID>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Hardware feature register"]
    #[inline(always)]
    pub const fn hcon(self) -> HCON {
        unsafe { <HCON>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - UHS-1 register"]
    #[inline(always)]
    pub const fn uhs(self) -> UHS {
        unsafe { <UHS>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Card reset register"]
    #[inline(always)]
    pub const fn rst_n(self) -> RST_N {
        unsafe { <RST_N>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x80 - Burst mode transfer configuration register"]
    #[inline(always)]
    pub const fn bmod(self) -> BMOD {
        unsafe { <BMOD>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Poll demand configuration register"]
    #[inline(always)]
    pub const fn pldmnd(self) -> PLDMND {
        unsafe { <PLDMND>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Descriptor base address register"]
    #[inline(always)]
    pub const fn dbaddr(self) -> DBADDR {
        unsafe { <DBADDR>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - IDMAC status register"]
    #[inline(always)]
    pub const fn idsts(self) -> IDSTS {
        unsafe { <IDSTS>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - IDMAC interrupt enable register"]
    #[inline(always)]
    pub const fn idinten(self) -> IDINTEN {
        unsafe { <IDINTEN>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Host descriptor address pointer"]
    #[inline(always)]
    pub const fn dscaddr(self) -> DSCADDR {
        unsafe { <DSCADDR>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Host buffer address pointer register"]
    #[inline(always)]
    pub const fn bufaddr(self) -> BUFADDR {
        unsafe { <BUFADDR>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x100 - Card Threshold Control register"]
    #[inline(always)]
    pub const fn cardthrctl(self) -> CARDTHRCTL {
        unsafe { <CARDTHRCTL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x10c - eMMC DDR register"]
    #[inline(always)]
    pub const fn emmcddr(self) -> EMMCDDR {
        unsafe { <EMMCDDR>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Enable Phase Shift register"]
    #[inline(always)]
    pub const fn enshift(self) -> ENSHIFT {
        unsafe { <ENSHIFT>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x200 - CPU write and read transmit data by FIFO"]
    #[inline(always)]
    pub const fn buffifo(self) -> BUFFIFO {
        unsafe { <BUFFIFO>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x800 - SDIO control register."]
    #[inline(always)]
    pub const fn clk_edge_sel(self) -> CLK_EDGE_SEL {
        unsafe { <CLK_EDGE_SEL>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - SDIO raw ints register."]
    #[inline(always)]
    pub const fn raw_ints(self) -> RAW_INTS {
        unsafe { <RAW_INTS>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - SDIO DLL clock control register."]
    #[inline(always)]
    pub const fn dll_clk_conf(self) -> DLL_CLK_CONF {
        unsafe { <DLL_CLK_CONF>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x80c - SDIO DLL configuration register."]
    #[inline(always)]
    pub const fn dll_conf(self) -> DLL_CONF {
        unsafe { <DLL_CONF>::from_ptr(self.ptr.wrapping_add(2060).cast()) }
    }
}
#[doc = "Control register\n\nRead-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "Control register"]
pub mod ctrl;
#[doc = "Clock divider configuration register\n\nRead-write, reset value `0`. Fields: [`R`](clkdiv::R), [`W`](clkdiv::W)."]
pub type CLKDIV = crate::Reg<clkdiv::CLKDIV_SPEC>;
#[doc = "Clock divider configuration register"]
pub mod clkdiv;
#[doc = "Clock source selection register\n\nRead-write, reset value `0`. Fields: [`R`](clksrc::R), [`W`](clksrc::W)."]
pub type CLKSRC = crate::Reg<clksrc::CLKSRC_SPEC>;
#[doc = "Clock source selection register"]
pub mod clksrc;
#[doc = "Clock enable register\n\nRead-write, reset value `0`. Fields: [`R`](clkena::R), [`W`](clkena::W)."]
pub type CLKENA = crate::Reg<clkena::CLKENA_SPEC>;
#[doc = "Clock enable register"]
pub mod clkena;
#[doc = "Data and response timeout configuration register\n\nRead-write, reset value `0xffff_ff40`. Fields: [`R`](tmout::R), [`W`](tmout::W)."]
pub type TMOUT = crate::Reg<tmout::TMOUT_SPEC>;
#[doc = "Data and response timeout configuration register"]
pub mod tmout;
#[doc = "Card bus width configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ctype::R), [`W`](ctype::W)."]
pub type CTYPE = crate::Reg<ctype::CTYPE_SPEC>;
#[doc = "Card bus width configuration register"]
pub mod ctype;
#[doc = "Card data block size configuration register\n\nRead-write, reset value `0x0200`. Fields: [`R`](blksiz::R), [`W`](blksiz::W)."]
pub type BLKSIZ = crate::Reg<blksiz::BLKSIZ_SPEC>;
#[doc = "Card data block size configuration register"]
pub mod blksiz;
#[doc = "Data transfer length configuration register\n\nRead-write, reset value `0x0200`. Fields: [`R`](bytcnt::R), [`W`](bytcnt::W)."]
pub type BYTCNT = crate::Reg<bytcnt::BYTCNT_SPEC>;
#[doc = "Data transfer length configuration register"]
pub mod bytcnt;
#[doc = "SDIO interrupt mask register\n\nRead-write, reset value `0`. Fields: [`R`](intmask::R), [`W`](intmask::W)."]
pub type INTMASK = crate::Reg<intmask::INTMASK_SPEC>;
#[doc = "SDIO interrupt mask register"]
pub mod intmask;
#[doc = "Command argument data register\n\nRead-write, reset value `0`. Fields: [`R`](cmdarg::R), [`W`](cmdarg::W)."]
pub type CMDARG = crate::Reg<cmdarg::CMDARG_SPEC>;
#[doc = "Command argument data register"]
pub mod cmdarg;
#[doc = "Command and boot configuration register\n\nRead-write, reset value `0x2000_0000`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "Command and boot configuration register"]
pub mod cmd;
#[doc = "Response data register\n\nRead-only, reset value `0`. Fields: [`R`](resp0::R)."]
pub type RESP0 = crate::Reg<resp0::RESP0_SPEC>;
#[doc = "Response data register"]
pub mod resp0;
#[doc = "Long response data register\n\nRead-only, reset value `0`. Fields: [`R`](resp1::R)."]
pub type RESP1 = crate::Reg<resp1::RESP1_SPEC>;
#[doc = "Long response data register"]
pub mod resp1;
#[doc = "Long response data register\n\nRead-only, reset value `0`. Fields: [`R`](resp2::R)."]
pub type RESP2 = crate::Reg<resp2::RESP2_SPEC>;
#[doc = "Long response data register"]
pub mod resp2;
#[doc = "Long response data register\n\nRead-only, reset value `0`. Fields: [`R`](resp3::R)."]
pub type RESP3 = crate::Reg<resp3::RESP3_SPEC>;
#[doc = "Long response data register"]
pub mod resp3;
#[doc = "Masked interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](mintsts::R)."]
pub type MINTSTS = crate::Reg<mintsts::MINTSTS_SPEC>;
#[doc = "Masked interrupt status register"]
pub mod mintsts;
#[doc = "Raw interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](rintsts::R), [`W`](rintsts::W)."]
pub type RINTSTS = crate::Reg<rintsts::RINTSTS_SPEC>;
#[doc = "Raw interrupt status register"]
pub mod rintsts;
#[doc = "SD/MMC status register\n\nRead-only, reset value `0x0716`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "SD/MMC status register"]
pub mod status;
#[doc = "FIFO configuration register\n\nRead-write, reset value `0`. Fields: [`R`](fifoth::R), [`W`](fifoth::W)."]
pub type FIFOTH = crate::Reg<fifoth::FIFOTH_SPEC>;
#[doc = "FIFO configuration register"]
pub mod fifoth;
#[doc = "Card detect register\n\nRead-only, reset value `0`. Fields: [`R`](cdetect::R)."]
pub type CDETECT = crate::Reg<cdetect::CDETECT_SPEC>;
#[doc = "Card detect register"]
pub mod cdetect;
#[doc = "Card write protection (WP) status register\n\nRead-only, reset value `0`. Fields: [`R`](wrtprt::R)."]
pub type WRTPRT = crate::Reg<wrtprt::WRTPRT_SPEC>;
#[doc = "Card write protection (WP) status register"]
pub mod wrtprt;
#[doc = "Transferred byte count register\n\nRead-only, reset value `0`. Fields: [`R`](tcbcnt::R)."]
pub type TCBCNT = crate::Reg<tcbcnt::TCBCNT_SPEC>;
#[doc = "Transferred byte count register"]
pub mod tcbcnt;
#[doc = "Transferred byte count register\n\nRead-only, reset value `0`. Fields: [`R`](tbbcnt::R)."]
pub type TBBCNT = crate::Reg<tbbcnt::TBBCNT_SPEC>;
#[doc = "Transferred byte count register"]
pub mod tbbcnt;
#[doc = "Debounce filter time configuration register\n\nRead-write, reset value `0`. Fields: [`R`](debnce::R), [`W`](debnce::W)."]
pub type DEBNCE = crate::Reg<debnce::DEBNCE_SPEC>;
#[doc = "Debounce filter time configuration register"]
pub mod debnce;
#[doc = "User ID (scratchpad) register\n\nRead-write, reset value `0`. Fields: [`R`](usrid::R), [`W`](usrid::W)."]
pub type USRID = crate::Reg<usrid::USRID_SPEC>;
#[doc = "User ID (scratchpad) register"]
pub mod usrid;
#[doc = "Version ID (scratchpad) register\n\nRead-only, reset value `0x5432_270a`. Fields: [`R`](verid::R)."]
pub type VERID = crate::Reg<verid::VERID_SPEC>;
#[doc = "Version ID (scratchpad) register"]
pub mod verid;
#[doc = "Hardware feature register\n\nRead-only, reset value `0x0344_4cc3`. Fields: [`R`](hcon::R)."]
pub type HCON = crate::Reg<hcon::HCON_SPEC>;
#[doc = "Hardware feature register"]
pub mod hcon;
#[doc = "UHS-1 register\n\nRead-write, reset value `0`. Fields: [`R`](uhs::R), [`W`](uhs::W)."]
pub type UHS = crate::Reg<uhs::UHS_SPEC>;
#[doc = "UHS-1 register"]
pub mod uhs;
#[doc = "Card reset register\n\nRead-write, reset value `0x01`. Fields: [`R`](rst_n::R), [`W`](rst_n::W)."]
pub type RST_N = crate::Reg<rst_n::RST_N_SPEC>;
#[doc = "Card reset register"]
pub mod rst_n;
#[doc = "Burst mode transfer configuration register\n\nRead-write, reset value `0`. Fields: [`R`](bmod::R), [`W`](bmod::W)."]
pub type BMOD = crate::Reg<bmod::BMOD_SPEC>;
#[doc = "Burst mode transfer configuration register"]
pub mod bmod;
#[doc = "Poll demand configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](pldmnd::W)."]
pub type PLDMND = crate::Reg<pldmnd::PLDMND_SPEC>;
#[doc = "Poll demand configuration register"]
pub mod pldmnd;
#[doc = "Descriptor base address register\n\nRead-write, reset value `0`. Fields: [`R`](dbaddr::R), [`W`](dbaddr::W)."]
pub type DBADDR = crate::Reg<dbaddr::DBADDR_SPEC>;
#[doc = "Descriptor base address register"]
pub mod dbaddr;
#[doc = "IDMAC status register\n\nRead-write, reset value `0`. Fields: [`R`](idsts::R), [`W`](idsts::W)."]
pub type IDSTS = crate::Reg<idsts::IDSTS_SPEC>;
#[doc = "IDMAC status register"]
pub mod idsts;
#[doc = "IDMAC interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](idinten::R), [`W`](idinten::W)."]
pub type IDINTEN = crate::Reg<idinten::IDINTEN_SPEC>;
#[doc = "IDMAC interrupt enable register"]
pub mod idinten;
#[doc = "Host descriptor address pointer\n\nRead-only, reset value `0`. Fields: [`R`](dscaddr::R)."]
pub type DSCADDR = crate::Reg<dscaddr::DSCADDR_SPEC>;
#[doc = "Host descriptor address pointer"]
pub mod dscaddr;
#[doc = "Host buffer address pointer register\n\nRead-only, reset value `0`. Fields: [`R`](bufaddr::R)."]
pub type BUFADDR = crate::Reg<bufaddr::BUFADDR_SPEC>;
#[doc = "Host buffer address pointer register"]
pub mod bufaddr;
#[doc = "Card Threshold Control register\n\nRead-write, reset value `0`. Fields: [`R`](cardthrctl::R), [`W`](cardthrctl::W)."]
pub type CARDTHRCTL = crate::Reg<cardthrctl::CARDTHRCTL_SPEC>;
#[doc = "Card Threshold Control register"]
pub mod cardthrctl;
#[doc = "eMMC DDR register\n\nRead-write, reset value `0`. Fields: [`R`](emmcddr::R), [`W`](emmcddr::W)."]
pub type EMMCDDR = crate::Reg<emmcddr::EMMCDDR_SPEC>;
#[doc = "eMMC DDR register"]
pub mod emmcddr;
#[doc = "Enable Phase Shift register\n\nRead-write, reset value `0`. Fields: [`R`](enshift::R), [`W`](enshift::W)."]
pub type ENSHIFT = crate::Reg<enshift::ENSHIFT_SPEC>;
#[doc = "Enable Phase Shift register"]
pub mod enshift;
#[doc = "CPU write and read transmit data by FIFO\n\nRead-write, reset value `0`. Fields: [`R`](buffifo::R), [`W`](buffifo::W)."]
pub type BUFFIFO = crate::Reg<buffifo::BUFFIFO_SPEC>;
#[doc = "CPU write and read transmit data by FIFO"]
pub mod buffifo;
#[doc = "SDIO control register.\n\nRead-write, reset value `0x0082_0200`. Fields: [`R`](clk_edge_sel::R), [`W`](clk_edge_sel::W)."]
pub type CLK_EDGE_SEL = crate::Reg<clk_edge_sel::CLK_EDGE_SEL_SPEC>;
#[doc = "SDIO control register."]
pub mod clk_edge_sel;
#[doc = "SDIO raw ints register.\n\nRead-only, reset value `0`. Fields: [`R`](raw_ints::R)."]
pub type RAW_INTS = crate::Reg<raw_ints::RAW_INTS_SPEC>;
#[doc = "SDIO raw ints register."]
pub mod raw_ints;
#[doc = "SDIO DLL clock control register.\n\nRead-write, reset value `0`. Fields: [`R`](dll_clk_conf::R), [`W`](dll_clk_conf::W)."]
pub type DLL_CLK_CONF = crate::Reg<dll_clk_conf::DLL_CLK_CONF_SPEC>;
#[doc = "SDIO DLL clock control register."]
pub mod dll_clk_conf;
#[doc = "SDIO DLL configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](dll_conf::R), [`W`](dll_conf::W)."]
pub type DLL_CONF = crate::Reg<dll_conf::DLL_CONF_SPEC>;
#[doc = "SDIO DLL configuration register."]
pub mod dll_conf;
