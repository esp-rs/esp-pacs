#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing CMPR?_CFG, CMPR?_VALUE0, CMPR?_VALUE1, GEN?_CFG0, GEN?_FORCE, GEN?_A, GEN?_B, DB?_CFG, DB?_FED_CFG, DB?_RED_CFG, CHOPPER?_CFG, TZ?_CFG0, TZ?_CFG1, TZ?_STATUS"]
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
    #[doc = "0x00 - Transfer status and update method for time stamp registers A and B"]
    #[inline(always)]
    pub const fn cmpr_cfg(self) -> CMPR_CFG {
        unsafe { <CMPR_CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Shadow register for register A."]
    #[inline(always)]
    pub const fn cmpr_value0(self) -> CMPR_VALUE0 {
        unsafe { <CMPR_VALUE0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Shadow register for register B."]
    #[inline(always)]
    pub const fn cmpr_value1(self) -> CMPR_VALUE1 {
        unsafe { <CMPR_VALUE1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Fault event T0 and T1 handling"]
    #[inline(always)]
    pub const fn gen_cfg0(self) -> GEN_CFG0 {
        unsafe { <GEN_CFG0>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Permissives to force PWMxA and PWMxB outputs by software"]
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
    #[doc = "0x1c - dead time type selection and configuration"]
    #[inline(always)]
    pub const fn db_cfg(self) -> DB_CFG {
        unsafe { <DB_CFG>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Shadow register for falling edge delay (FED)."]
    #[inline(always)]
    pub const fn db_fed_cfg(self) -> DB_FED_CFG {
        unsafe { <DB_FED_CFG>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Shadow register for rising edge delay (RED)."]
    #[inline(always)]
    pub const fn db_red_cfg(self) -> DB_RED_CFG {
        unsafe { <DB_RED_CFG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Carrier enable and configuratoin"]
    #[inline(always)]
    pub const fn chopper_cfg(self) -> CHOPPER_CFG {
        unsafe { <CHOPPER_CFG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Actions on PWMxA and PWMxB trip events"]
    #[inline(always)]
    pub const fn tz_cfg0(self) -> TZ_CFG0 {
        unsafe { <TZ_CFG0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Software triggers for fault handler actions"]
    #[inline(always)]
    pub const fn tz_cfg1(self) -> TZ_CFG1 {
        unsafe { <TZ_CFG1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Status of fault events."]
    #[inline(always)]
    pub const fn tz_status(self) -> TZ_STATUS {
        unsafe { <TZ_STATUS>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
}
#[doc = "Transfer status and update method for time stamp registers A and B\n\nRead-write, reset value `0`. Fields: [`R`](cmpr_cfg::R), [`W`](cmpr_cfg::W)."]
pub type CMPR_CFG = crate::Reg<cmpr_cfg::CMPR_CFG_SPEC>;
#[doc = "Transfer status and update method for time stamp registers A and B"]
pub mod cmpr_cfg;
#[doc = "Shadow register for register A.\n\nRead-write, reset value `0`. Fields: [`R`](cmpr_value0::R), [`W`](cmpr_value0::W)."]
pub type CMPR_VALUE0 = crate::Reg<cmpr_value0::CMPR_VALUE0_SPEC>;
#[doc = "Shadow register for register A."]
pub mod cmpr_value0;
#[doc = "Shadow register for register B.\n\nRead-write, reset value `0`. Fields: [`R`](cmpr_value1::R), [`W`](cmpr_value1::W)."]
pub type CMPR_VALUE1 = crate::Reg<cmpr_value1::CMPR_VALUE1_SPEC>;
#[doc = "Shadow register for register B."]
pub mod cmpr_value1;
#[doc = "Fault event T0 and T1 handling\n\nRead-write, reset value `0`. Fields: [`R`](gen_cfg0::R), [`W`](gen_cfg0::W)."]
pub type GEN_CFG0 = crate::Reg<gen_cfg0::GEN_CFG0_SPEC>;
#[doc = "Fault event T0 and T1 handling"]
pub mod gen_cfg0;
#[doc = "Permissives to force PWMxA and PWMxB outputs by software\n\nRead-write, reset value `0x20`. Fields: [`R`](gen_force::R), [`W`](gen_force::W)."]
pub type GEN_FORCE = crate::Reg<gen_force::GEN_FORCE_SPEC>;
#[doc = "Permissives to force PWMxA and PWMxB outputs by software"]
pub mod gen_force;
#[doc = "Actions triggered by events on PWMx%s\n\nRead-write, reset value `0`. Fields: [`R`](gen_::R), [`W`](gen_::W)."]
pub type GEN = crate::Reg<gen_::GEN_SPEC>;
#[doc = "Actions triggered by events on PWMx%s"]
pub mod gen_;
#[doc = "dead time type selection and configuration\n\nRead-write, reset value `0x0001_8000`. Fields: [`R`](db_cfg::R), [`W`](db_cfg::W)."]
pub type DB_CFG = crate::Reg<db_cfg::DB_CFG_SPEC>;
#[doc = "dead time type selection and configuration"]
pub mod db_cfg;
#[doc = "Shadow register for falling edge delay (FED).\n\nRead-write, reset value `0`. Fields: [`R`](db_fed_cfg::R), [`W`](db_fed_cfg::W)."]
pub type DB_FED_CFG = crate::Reg<db_fed_cfg::DB_FED_CFG_SPEC>;
#[doc = "Shadow register for falling edge delay (FED)."]
pub mod db_fed_cfg;
#[doc = "Shadow register for rising edge delay (RED).\n\nRead-write, reset value `0`. Fields: [`R`](db_red_cfg::R), [`W`](db_red_cfg::W)."]
pub type DB_RED_CFG = crate::Reg<db_red_cfg::DB_RED_CFG_SPEC>;
#[doc = "Shadow register for rising edge delay (RED)."]
pub mod db_red_cfg;
#[doc = "Carrier enable and configuratoin\n\nRead-write, reset value `0`. Fields: [`R`](chopper_cfg::R), [`W`](chopper_cfg::W)."]
pub type CHOPPER_CFG = crate::Reg<chopper_cfg::CHOPPER_CFG_SPEC>;
#[doc = "Carrier enable and configuratoin"]
pub mod chopper_cfg;
#[doc = "Actions on PWMxA and PWMxB trip events\n\nRead-write, reset value `0`. Fields: [`R`](tz_cfg0::R), [`W`](tz_cfg0::W)."]
pub type TZ_CFG0 = crate::Reg<tz_cfg0::TZ_CFG0_SPEC>;
#[doc = "Actions on PWMxA and PWMxB trip events"]
pub mod tz_cfg0;
#[doc = "Software triggers for fault handler actions\n\nRead-write, reset value `0`. Fields: [`R`](tz_cfg1::R), [`W`](tz_cfg1::W)."]
pub type TZ_CFG1 = crate::Reg<tz_cfg1::TZ_CFG1_SPEC>;
#[doc = "Software triggers for fault handler actions"]
pub mod tz_cfg1;
#[doc = "Status of fault events.\n\nRead-only, reset value `0`. Fields: [`R`](tz_status::R)."]
pub type TZ_STATUS = crate::Reg<tz_status::TZ_STATUS_SPEC>;
#[doc = "Status of fault events."]
pub mod tz_status;
