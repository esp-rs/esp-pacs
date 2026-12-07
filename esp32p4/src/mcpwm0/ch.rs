#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing GEN?_STMP_CFG, GEN?_TSTMP_A, GEN?_TSTMP_B, GEN?_CFG0, GEN?_FORCE, GEN?_A, GEN?_B, DT?_CFG, DT?_FED_CFG, DT?_RED_CFG, CARRIER?_CFG, FH?_CFG0, FH?_CFG1, FH?_STATUS"]
pub struct CH {
    ptr: *mut u8,
}
unsafe impl Send for CH {}
unsafe impl crate::FromPtr for CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CH {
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
    #[doc = "0x00 - Generator0 time stamp registers A and B transfer status and update method register"]
    #[inline(always)]
    pub const fn gen_stmp_cfg(self) -> GEN_STMP_CFG {
        unsafe { <GEN_STMP_CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Generator0 time stamp A's shadow register"]
    #[inline(always)]
    pub const fn gen_tstmp_a(self) -> GEN_TSTMP_A {
        unsafe { <GEN_TSTMP_A>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Generator0 time stamp B's shadow register"]
    #[inline(always)]
    pub const fn gen_tstmp_b(self) -> GEN_TSTMP_B {
        unsafe { <GEN_TSTMP_B>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Generator0 fault event T0 and T1 configuration register"]
    #[inline(always)]
    pub const fn gen_cfg0(self) -> GEN_CFG0 {
        unsafe { <GEN_CFG0>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Generator0 output signal force mode register."]
    #[inline(always)]
    pub const fn gen_force(self) -> GEN_FORCE {
        unsafe { <GEN_FORCE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14..0x1c - Actions triggered by events on PWMx%s"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `GENA` register.</div>"]
    #[inline(always)]
    pub const fn gen_(self, n: usize) -> GEN {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <GEN>::from_ptr(self.ptr.wrapping_add(20 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x14..0x1c - Actions triggered by events on PWMx%s"]
    #[inline(always)]
    pub fn gen__iter(self) -> crate::ArrayIter<GEN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(20), 4, 2) }
    }
    #[doc = "0x1c - Dead time configuration register"]
    #[inline(always)]
    pub const fn dt_cfg(self) -> DT_CFG {
        unsafe { <DT_CFG>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Falling edge delay (FED) shadow register"]
    #[inline(always)]
    pub const fn dt_fed_cfg(self) -> DT_FED_CFG {
        unsafe { <DT_FED_CFG>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Rising edge delay (RED) shadow register"]
    #[inline(always)]
    pub const fn dt_red_cfg(self) -> DT_RED_CFG {
        unsafe { <DT_RED_CFG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Carrier0 configuration register"]
    #[inline(always)]
    pub const fn carrier_cfg(self) -> CARRIER_CFG {
        unsafe { <CARRIER_CFG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - PWM0 A and PWM0 B trip events actions configuration register"]
    #[inline(always)]
    pub const fn fh_cfg0(self) -> FH_CFG0 {
        unsafe { <FH_CFG0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Software triggers for fault handler actions configuration register"]
    #[inline(always)]
    pub const fn fh_cfg1(self) -> FH_CFG1 {
        unsafe { <FH_CFG1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Fault events status register"]
    #[inline(always)]
    pub const fn fh_status(self) -> FH_STATUS {
        unsafe { <FH_STATUS>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
}
#[doc = "Generator0 time stamp registers A and B transfer status and update method register\n\nRead-write, reset value `0`. Fields: [`R`](gen_stmp_cfg::R), [`W`](gen_stmp_cfg::W)."]
pub type GEN_STMP_CFG = crate::Reg<gen_stmp_cfg::GEN_STMP_CFG_SPEC>;
#[doc = "Generator0 time stamp registers A and B transfer status and update method register"]
pub mod gen_stmp_cfg;
#[doc = "Generator0 time stamp A's shadow register\n\nRead-write, reset value `0`. Fields: [`R`](gen_tstmp_a::R), [`W`](gen_tstmp_a::W)."]
pub type GEN_TSTMP_A = crate::Reg<gen_tstmp_a::GEN_TSTMP_A_SPEC>;
#[doc = "Generator0 time stamp A's shadow register"]
pub mod gen_tstmp_a;
#[doc = "Generator0 time stamp B's shadow register\n\nRead-write, reset value `0`. Fields: [`R`](gen_tstmp_b::R), [`W`](gen_tstmp_b::W)."]
pub type GEN_TSTMP_B = crate::Reg<gen_tstmp_b::GEN_TSTMP_B_SPEC>;
#[doc = "Generator0 time stamp B's shadow register"]
pub mod gen_tstmp_b;
#[doc = "Generator0 fault event T0 and T1 configuration register\n\nRead-write, reset value `0`. Fields: [`R`](gen_cfg0::R), [`W`](gen_cfg0::W)."]
pub type GEN_CFG0 = crate::Reg<gen_cfg0::GEN_CFG0_SPEC>;
#[doc = "Generator0 fault event T0 and T1 configuration register"]
pub mod gen_cfg0;
#[doc = "Generator0 output signal force mode register.\n\nRead-write, reset value `0x20`. Fields: [`R`](gen_force::R), [`W`](gen_force::W)."]
pub type GEN_FORCE = crate::Reg<gen_force::GEN_FORCE_SPEC>;
#[doc = "Generator0 output signal force mode register."]
pub mod gen_force;
#[doc = "Actions triggered by events on PWMx%s\n\nRead-write, reset value `0`. Fields: [`R`](gen_::R), [`W`](gen_::W)."]
pub type GEN = crate::Reg<gen_::GEN_SPEC>;
#[doc = "Actions triggered by events on PWMx%s"]
pub mod gen_;
#[doc = "Dead time configuration register\n\nRead-write, reset value `0x0001_8000`. Fields: [`R`](dt_cfg::R), [`W`](dt_cfg::W)."]
pub type DT_CFG = crate::Reg<dt_cfg::DT_CFG_SPEC>;
#[doc = "Dead time configuration register"]
pub mod dt_cfg;
#[doc = "Falling edge delay (FED) shadow register\n\nRead-write, reset value `0`. Fields: [`R`](dt_fed_cfg::R), [`W`](dt_fed_cfg::W)."]
pub type DT_FED_CFG = crate::Reg<dt_fed_cfg::DT_FED_CFG_SPEC>;
#[doc = "Falling edge delay (FED) shadow register"]
pub mod dt_fed_cfg;
#[doc = "Rising edge delay (RED) shadow register\n\nRead-write, reset value `0`. Fields: [`R`](dt_red_cfg::R), [`W`](dt_red_cfg::W)."]
pub type DT_RED_CFG = crate::Reg<dt_red_cfg::DT_RED_CFG_SPEC>;
#[doc = "Rising edge delay (RED) shadow register"]
pub mod dt_red_cfg;
#[doc = "Carrier0 configuration register\n\nRead-write, reset value `0`. Fields: [`R`](carrier_cfg::R), [`W`](carrier_cfg::W)."]
pub type CARRIER_CFG = crate::Reg<carrier_cfg::CARRIER_CFG_SPEC>;
#[doc = "Carrier0 configuration register"]
pub mod carrier_cfg;
#[doc = "PWM0 A and PWM0 B trip events actions configuration register\n\nRead-write, reset value `0`. Fields: [`R`](fh_cfg0::R), [`W`](fh_cfg0::W)."]
pub type FH_CFG0 = crate::Reg<fh_cfg0::FH_CFG0_SPEC>;
#[doc = "PWM0 A and PWM0 B trip events actions configuration register"]
pub mod fh_cfg0;
#[doc = "Software triggers for fault handler actions configuration register\n\nRead-write, reset value `0`. Fields: [`R`](fh_cfg1::R), [`W`](fh_cfg1::W)."]
pub type FH_CFG1 = crate::Reg<fh_cfg1::FH_CFG1_SPEC>;
#[doc = "Software triggers for fault handler actions configuration register"]
pub mod fh_cfg1;
#[doc = "Fault events status register\n\nRead-only, reset value `0`. Fields: [`R`](fh_status::R)."]
pub type FH_STATUS = crate::Reg<fh_status::FH_STATUS_SPEC>;
#[doc = "Fault events status register"]
pub mod fh_status;
