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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn gotgctl(self) -> GOTGCTL {
        unsafe { <GOTGCTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn gotgint(self) -> GOTGINT {
        unsafe { <GOTGINT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn gahbcfg(self) -> GAHBCFG {
        unsafe { <GAHBCFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn gusbcfg(self) -> GUSBCFG {
        unsafe { <GUSBCFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn grstctl(self) -> GRSTCTL {
        unsafe { <GRSTCTL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn gintsts(self) -> GINTSTS {
        unsafe { <GINTSTS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn gintmsk(self) -> GINTMSK {
        unsafe { <GINTMSK>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn grxstsr(self) -> GRXSTSR {
        unsafe { <GRXSTSR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn grxstsp(self) -> GRXSTSP {
        unsafe { <GRXSTSP>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn grxfsiz(self) -> GRXFSIZ {
        unsafe { <GRXFSIZ>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn gnptxfsiz(self) -> GNPTXFSIZ {
        unsafe { <GNPTXFSIZ>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn gnptxsts(self) -> GNPTXSTS {
        unsafe { <GNPTXSTS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn gsnpsid(self) -> GSNPSID {
        unsafe { <GSNPSID>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn ghwcfg1(self) -> GHWCFG1 {
        unsafe { <GHWCFG1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn ghwcfg2(self) -> GHWCFG2 {
        unsafe { <GHWCFG2>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn ghwcfg3(self) -> GHWCFG3 {
        unsafe { <GHWCFG3>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn ghwcfg4(self) -> GHWCFG4 {
        unsafe { <GHWCFG4>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn gdfifocfg(self) -> GDFIFOCFG {
        unsafe { <GDFIFOCFG>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn hptxfsiz(self) -> HPTXFSIZ {
        unsafe { <HPTXFSIZ>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104..0x114 - "]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `DIEPTXF1` register.</div>"]
    #[inline(always)]
    pub const fn dieptxf(self, n: usize) -> DIEPTXF {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <DIEPTXF>::from_ptr(self.ptr.wrapping_add(260 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x104..0x114 - "]
    #[inline(always)]
    pub fn dieptxf_iter(self) -> crate::ArrayIter<DIEPTXF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(260), 4, 4) }
    }
    #[doc = "0x400 - "]
    #[inline(always)]
    pub const fn hcfg(self) -> HCFG {
        unsafe { <HCFG>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - "]
    #[inline(always)]
    pub const fn hfir(self) -> HFIR {
        unsafe { <HFIR>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - "]
    #[inline(always)]
    pub const fn hfnum(self) -> HFNUM {
        unsafe { <HFNUM>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x410 - "]
    #[inline(always)]
    pub const fn hptxsts(self) -> HPTXSTS {
        unsafe { <HPTXSTS>::from_ptr(self.ptr.wrapping_add(1040).cast()) }
    }
    #[doc = "0x414 - "]
    #[inline(always)]
    pub const fn haint(self) -> HAINT {
        unsafe { <HAINT>::from_ptr(self.ptr.wrapping_add(1044).cast()) }
    }
    #[doc = "0x418 - "]
    #[inline(always)]
    pub const fn haintmsk(self) -> HAINTMSK {
        unsafe { <HAINTMSK>::from_ptr(self.ptr.wrapping_add(1048).cast()) }
    }
    #[doc = "0x41c - "]
    #[inline(always)]
    pub const fn hflbaddr(self) -> HFLBADDR {
        unsafe { <HFLBADDR>::from_ptr(self.ptr.wrapping_add(1052).cast()) }
    }
    #[doc = "0x440 - "]
    #[inline(always)]
    pub const fn hprt(self) -> HPRT {
        unsafe { <HPRT>::from_ptr(self.ptr.wrapping_add(1088).cast()) }
    }
    #[doc = "0x500..0x600 - Cluster HC%s, containing HCCHAR?, HCINT?, HCINTMSK?, HCTSIZ?, HCDMA?, HCDMAB?"]
    #[inline(always)]
    pub const fn hc(self, n: usize) -> HC {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <HC>::from_ptr(self.ptr.wrapping_add(1280 + n * 32).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x500..0x600 - Cluster HC%s, containing HCCHAR?, HCINT?, HCINTMSK?, HCTSIZ?, HCDMA?, HCDMAB?"]
    #[inline(always)]
    pub fn hc_iter(self) -> crate::ArrayIter<HC> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1280), 32, 8) }
    }
    #[doc = "0x800 - "]
    #[inline(always)]
    pub const fn dcfg(self) -> DCFG {
        unsafe { <DCFG>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - "]
    #[inline(always)]
    pub const fn dctl(self) -> DCTL {
        unsafe { <DCTL>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - "]
    #[inline(always)]
    pub const fn dsts(self) -> DSTS {
        unsafe { <DSTS>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x810 - "]
    #[inline(always)]
    pub const fn diepmsk(self) -> DIEPMSK {
        unsafe { <DIEPMSK>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - "]
    #[inline(always)]
    pub const fn doepmsk(self) -> DOEPMSK {
        unsafe { <DOEPMSK>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - "]
    #[inline(always)]
    pub const fn daint(self) -> DAINT {
        unsafe { <DAINT>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - "]
    #[inline(always)]
    pub const fn daintmsk(self) -> DAINTMSK {
        unsafe { <DAINTMSK>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x828 - "]
    #[inline(always)]
    pub const fn dvbusdis(self) -> DVBUSDIS {
        unsafe { <DVBUSDIS>::from_ptr(self.ptr.wrapping_add(2088).cast()) }
    }
    #[doc = "0x82c - "]
    #[inline(always)]
    pub const fn dvbuspulse(self) -> DVBUSPULSE {
        unsafe { <DVBUSPULSE>::from_ptr(self.ptr.wrapping_add(2092).cast()) }
    }
    #[doc = "0x830 - "]
    #[inline(always)]
    pub const fn dthrctl(self) -> DTHRCTL {
        unsafe { <DTHRCTL>::from_ptr(self.ptr.wrapping_add(2096).cast()) }
    }
    #[doc = "0x834 - "]
    #[inline(always)]
    pub const fn diepempmsk(self) -> DIEPEMPMSK {
        unsafe { <DIEPEMPMSK>::from_ptr(self.ptr.wrapping_add(2100).cast()) }
    }
    #[doc = "0x900..0x920 - Device IN endpoint 0"]
    #[inline(always)]
    pub const fn in_ep0(self) -> IN_EP0 {
        unsafe { <IN_EP0>::from_ptr(self.ptr.wrapping_add(2304).cast()) }
    }
    #[doc = "0x920..0x9e0 - Device IN endpoints 1-6"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of cluster in the array. `n == 0` corresponds to `IN_EP1` cluster.</div>"]
    #[inline(always)]
    pub const fn in_ep(self, n: usize) -> IN_EP {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <IN_EP>::from_ptr(self.ptr.wrapping_add(2336 + n * 32).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x920..0x9e0 - Device IN endpoints 1-6"]
    #[inline(always)]
    pub fn in_ep_iter(self) -> crate::ArrayIter<IN_EP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2336), 32, 6) }
    }
    #[doc = "0xb00..0xb20 - Device OUT endpoint 0"]
    #[inline(always)]
    pub const fn out_ep0(self) -> OUT_EP0 {
        unsafe { <OUT_EP0>::from_ptr(self.ptr.wrapping_add(2816).cast()) }
    }
    #[doc = "0xb20..0xbe0 - Device OUT endpoints 1-6"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of cluster in the array. `n == 0` corresponds to `OUT_EP1` cluster.</div>"]
    #[inline(always)]
    pub const fn out_ep(self, n: usize) -> OUT_EP {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <OUT_EP>::from_ptr(self.ptr.wrapping_add(2848 + n * 32).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xb20..0xbe0 - Device OUT endpoints 1-6"]
    #[inline(always)]
    pub fn out_ep_iter(self) -> crate::ArrayIter<OUT_EP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2848), 32, 6) }
    }
    #[doc = "0xe00 - "]
    #[inline(always)]
    pub const fn pcgcctl(self) -> PCGCCTL {
        unsafe { <PCGCCTL>::from_ptr(self.ptr.wrapping_add(3584).cast()) }
    }
    #[doc = "0x1000..0x1040 - Read and write data to the USB FIFOs through this register."]
    #[inline(always)]
    pub const fn fifo(self, n: usize) -> FIFO {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <FIFO>::from_ptr(self.ptr.wrapping_add(4096 + n * 4096).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1000..0x1040 - Read and write data to the USB FIFOs through this register."]
    #[inline(always)]
    pub fn fifo_iter(self) -> crate::ArrayIter<FIFO> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4096), 4096, 16) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](gotgctl::R), [`W`](gotgctl::W)."]
pub type GOTGCTL = crate::Reg<gotgctl::GOTGCTL_SPEC>;
#[doc = ""]
pub mod gotgctl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](gotgint::R), [`W`](gotgint::W)."]
pub type GOTGINT = crate::Reg<gotgint::GOTGINT_SPEC>;
#[doc = ""]
pub mod gotgint;
#[doc = "Read-write, reset value `0`. Fields: [`R`](gahbcfg::R), [`W`](gahbcfg::W)."]
pub type GAHBCFG = crate::Reg<gahbcfg::GAHBCFG_SPEC>;
#[doc = ""]
pub mod gahbcfg;
#[doc = "Read-write, reset value `0x1440`. Fields: [`R`](gusbcfg::R), [`W`](gusbcfg::W)."]
pub type GUSBCFG = crate::Reg<gusbcfg::GUSBCFG_SPEC>;
#[doc = ""]
pub mod gusbcfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](grstctl::R), [`W`](grstctl::W)."]
pub type GRSTCTL = crate::Reg<grstctl::GRSTCTL_SPEC>;
#[doc = ""]
pub mod grstctl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](gintsts::R), [`W`](gintsts::W)."]
pub type GINTSTS = crate::Reg<gintsts::GINTSTS_SPEC>;
#[doc = ""]
pub mod gintsts;
#[doc = "Read-write, reset value `0`. Fields: [`R`](gintmsk::R), [`W`](gintmsk::W)."]
pub type GINTMSK = crate::Reg<gintmsk::GINTMSK_SPEC>;
#[doc = ""]
pub mod gintmsk;
#[doc = "Read-only, reset value `0`. Fields: [`R`](grxstsr::R)."]
pub type GRXSTSR = crate::Reg<grxstsr::GRXSTSR_SPEC>;
#[doc = ""]
pub mod grxstsr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](grxstsp::R)."]
pub type GRXSTSP = crate::Reg<grxstsp::GRXSTSP_SPEC>;
#[doc = ""]
pub mod grxstsp;
#[doc = "Read-write, reset value `0x0100`. Fields: [`R`](grxfsiz::R), [`W`](grxfsiz::W)."]
pub type GRXFSIZ = crate::Reg<grxfsiz::GRXFSIZ_SPEC>;
#[doc = ""]
pub mod grxfsiz;
#[doc = "Read-write, reset value `0x0100_0100`. Fields: [`R`](gnptxfsiz::R), [`W`](gnptxfsiz::W)."]
pub type GNPTXFSIZ = crate::Reg<gnptxfsiz::GNPTXFSIZ_SPEC>;
#[doc = ""]
pub mod gnptxfsiz;
#[doc = "Read-only, reset value `0x0004_0100`. Fields: [`R`](gnptxsts::R)."]
pub type GNPTXSTS = crate::Reg<gnptxsts::GNPTXSTS_SPEC>;
#[doc = ""]
pub mod gnptxsts;
#[doc = "Read-only, reset value `0x4f54_400a`. Fields: [`R`](gsnpsid::R)."]
pub type GSNPSID = crate::Reg<gsnpsid::GSNPSID_SPEC>;
#[doc = ""]
pub mod gsnpsid;
#[doc = "Read-only, reset value `0`. Fields: [`R`](ghwcfg1::R)."]
pub type GHWCFG1 = crate::Reg<ghwcfg1::GHWCFG1_SPEC>;
#[doc = ""]
pub mod ghwcfg1;
#[doc = "Read-only, reset value `0x224d_d930`. Fields: [`R`](ghwcfg2::R)."]
pub type GHWCFG2 = crate::Reg<ghwcfg2::GHWCFG2_SPEC>;
#[doc = ""]
pub mod ghwcfg2;
#[doc = "Read-only, reset value `0x0100_04b5`. Fields: [`R`](ghwcfg3::R)."]
pub type GHWCFG3 = crate::Reg<ghwcfg3::GHWCFG3_SPEC>;
#[doc = ""]
pub mod ghwcfg3;
#[doc = "Read-only, reset value `0xd3f0_a030`. Fields: [`R`](ghwcfg4::R)."]
pub type GHWCFG4 = crate::Reg<ghwcfg4::GHWCFG4_SPEC>;
#[doc = ""]
pub mod ghwcfg4;
#[doc = "Read-write, reset value `0`. Fields: [`R`](gdfifocfg::R), [`W`](gdfifocfg::W)."]
pub type GDFIFOCFG = crate::Reg<gdfifocfg::GDFIFOCFG_SPEC>;
#[doc = ""]
pub mod gdfifocfg;
#[doc = "Read-write, reset value `0x1000_0200`. Fields: [`R`](hptxfsiz::R), [`W`](hptxfsiz::W)."]
pub type HPTXFSIZ = crate::Reg<hptxfsiz::HPTXFSIZ_SPEC>;
#[doc = ""]
pub mod hptxfsiz;
#[doc = "Read-write, reset value `0x1000_0200`. Fields: [`R`](dieptxf::R), [`W`](dieptxf::W)."]
pub type DIEPTXF = crate::Reg<dieptxf::DIEPTXF_SPEC>;
#[doc = ""]
pub mod dieptxf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hcfg::R), [`W`](hcfg::W)."]
pub type HCFG = crate::Reg<hcfg::HCFG_SPEC>;
#[doc = ""]
pub mod hcfg;
#[doc = "Read-write, reset value `0x17d7`. Fields: [`R`](hfir::R), [`W`](hfir::W)."]
pub type HFIR = crate::Reg<hfir::HFIR_SPEC>;
#[doc = ""]
pub mod hfir;
#[doc = "Read-only, reset value `0x3fff`. Fields: [`R`](hfnum::R)."]
pub type HFNUM = crate::Reg<hfnum::HFNUM_SPEC>;
#[doc = ""]
pub mod hfnum;
#[doc = "Read-only, reset value `0x0008_0100`. Fields: [`R`](hptxsts::R)."]
pub type HPTXSTS = crate::Reg<hptxsts::HPTXSTS_SPEC>;
#[doc = ""]
pub mod hptxsts;
#[doc = "Read-only, reset value `0`. Fields: [`R`](haint::R)."]
pub type HAINT = crate::Reg<haint::HAINT_SPEC>;
#[doc = ""]
pub mod haint;
#[doc = "Read-write, reset value `0`. Fields: [`R`](haintmsk::R), [`W`](haintmsk::W)."]
pub type HAINTMSK = crate::Reg<haintmsk::HAINTMSK_SPEC>;
#[doc = ""]
pub mod haintmsk;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hflbaddr::R), [`W`](hflbaddr::W)."]
pub type HFLBADDR = crate::Reg<hflbaddr::HFLBADDR_SPEC>;
#[doc = ""]
pub mod hflbaddr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hprt::R), [`W`](hprt::W)."]
pub type HPRT = crate::Reg<hprt::HPRT_SPEC>;
#[doc = ""]
pub mod hprt;
#[doc = "Cluster HC%s, containing HCCHAR?, HCINT?, HCINTMSK?, HCTSIZ?, HCDMA?, HCDMAB?"]
pub use self::hc::HC;
#[doc = r"Cluster"]
#[doc = "Cluster HC%s, containing HCCHAR?, HCINT?, HCINTMSK?, HCTSIZ?, HCDMA?, HCDMAB?"]
pub mod hc;
#[doc = "Read-write, reset value `0x0810_0000`. Fields: [`R`](dcfg::R), [`W`](dcfg::W)."]
pub type DCFG = crate::Reg<dcfg::DCFG_SPEC>;
#[doc = ""]
pub mod dcfg;
#[doc = "Read-write, reset value `0x2000`. Fields: [`R`](dctl::R), [`W`](dctl::W)."]
pub type DCTL = crate::Reg<dctl::DCTL_SPEC>;
#[doc = ""]
pub mod dctl;
#[doc = "Read-only, reset value `0x02`. Fields: [`R`](dsts::R)."]
pub type DSTS = crate::Reg<dsts::DSTS_SPEC>;
#[doc = ""]
pub mod dsts;
#[doc = "Read-write, reset value `0`. Fields: [`R`](diepmsk::R), [`W`](diepmsk::W)."]
pub type DIEPMSK = crate::Reg<diepmsk::DIEPMSK_SPEC>;
#[doc = ""]
pub mod diepmsk;
#[doc = "Read-write, reset value `0`. Fields: [`R`](doepmsk::R), [`W`](doepmsk::W)."]
pub type DOEPMSK = crate::Reg<doepmsk::DOEPMSK_SPEC>;
#[doc = ""]
pub mod doepmsk;
#[doc = "Read-only, reset value `0`. Fields: [`R`](daint::R)."]
pub type DAINT = crate::Reg<daint::DAINT_SPEC>;
#[doc = ""]
pub mod daint;
#[doc = "Read-write, reset value `0`. Fields: [`R`](daintmsk::R), [`W`](daintmsk::W)."]
pub type DAINTMSK = crate::Reg<daintmsk::DAINTMSK_SPEC>;
#[doc = ""]
pub mod daintmsk;
#[doc = "Read-write, reset value `0x17d7`. Fields: [`R`](dvbusdis::R), [`W`](dvbusdis::W)."]
pub type DVBUSDIS = crate::Reg<dvbusdis::DVBUSDIS_SPEC>;
#[doc = ""]
pub mod dvbusdis;
#[doc = "Read-write, reset value `0x05b8`. Fields: [`R`](dvbuspulse::R), [`W`](dvbuspulse::W)."]
pub type DVBUSPULSE = crate::Reg<dvbuspulse::DVBUSPULSE_SPEC>;
#[doc = ""]
pub mod dvbuspulse;
#[doc = "Read-write, reset value `0x0802_0020`. Fields: [`R`](dthrctl::R), [`W`](dthrctl::W)."]
pub type DTHRCTL = crate::Reg<dthrctl::DTHRCTL_SPEC>;
#[doc = ""]
pub mod dthrctl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](diepempmsk::R), [`W`](diepempmsk::W)."]
pub type DIEPEMPMSK = crate::Reg<diepempmsk::DIEPEMPMSK_SPEC>;
#[doc = ""]
pub mod diepempmsk;
#[doc = "Device IN endpoint 0"]
pub use self::in_ep0::IN_EP0;
#[doc = r"Cluster"]
#[doc = "Device IN endpoint 0"]
pub mod in_ep0;
#[doc = "Device IN endpoints 1-6"]
pub use self::in_ep::IN_EP;
#[doc = r"Cluster"]
#[doc = "Device IN endpoints 1-6"]
pub mod in_ep;
#[doc = "Device OUT endpoint 0"]
pub use self::out_ep0::OUT_EP0;
#[doc = r"Cluster"]
#[doc = "Device OUT endpoint 0"]
pub mod out_ep0;
#[doc = "Device OUT endpoints 1-6"]
pub use self::out_ep::OUT_EP;
#[doc = r"Cluster"]
#[doc = "Device OUT endpoints 1-6"]
pub mod out_ep;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pcgcctl::R), [`W`](pcgcctl::W)."]
pub type PCGCCTL = crate::Reg<pcgcctl::PCGCCTL_SPEC>;
#[doc = ""]
pub mod pcgcctl;
#[doc = "Read and write data to the USB FIFOs through this register.\n\nRead-write, reset value `0`. Fields: [`R`](fifo::R), [`W`](fifo::W)."]
pub type FIFO = crate::Reg<fifo::FIFO_SPEC>;
#[doc = "Read and write data to the USB FIFOs through this register."]
pub mod fifo;
