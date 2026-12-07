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
    #[doc = "0x00 - CFG reg"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - reserved"]
    #[inline(always)]
    pub const fn debug_conf(self) -> DEBUG_CONF {
        unsafe { <DEBUG_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - condition key reg"]
    #[inline(always)]
    pub const fn condition_key0(self) -> CONDITION_KEY0 {
        unsafe { <CONDITION_KEY0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - condition key reg"]
    #[inline(always)]
    pub const fn condition_key1(self) -> CONDITION_KEY1 {
        unsafe { <CONDITION_KEY1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - condition key reg"]
    #[inline(always)]
    pub const fn condition_key2(self) -> CONDITION_KEY2 {
        unsafe { <CONDITION_KEY2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - condition key reg"]
    #[inline(always)]
    pub const fn condition_key3(self) -> CONDITION_KEY3 {
        unsafe { <CONDITION_KEY3>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - condition key reg"]
    #[inline(always)]
    pub const fn condition_key4(self) -> CONDITION_KEY4 {
        unsafe { <CONDITION_KEY4>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - condition key reg"]
    #[inline(always)]
    pub const fn condition_key5(self) -> CONDITION_KEY5 {
        unsafe { <CONDITION_KEY5>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - condition key reg"]
    #[inline(always)]
    pub const fn condition_key6(self) -> CONDITION_KEY6 {
        unsafe { <CONDITION_KEY6>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - condition key reg"]
    #[inline(always)]
    pub const fn condition_key7(self) -> CONDITION_KEY7 {
        unsafe { <CONDITION_KEY7>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - arbit cfg"]
    #[inline(always)]
    pub const fn arbit_cfg(self) -> ARBIT_CFG {
        unsafe { <ARBIT_CFG>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - sw read random reg"]
    #[inline(always)]
    pub const fn sw_read(self) -> SW_READ {
        unsafe { <SW_READ>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - sw read st reg"]
    #[inline(always)]
    pub const fn sw_read_st(self) -> SW_READ_ST {
        unsafe { <SW_READ_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - sw read data"]
    #[inline(always)]
    pub const fn crc_data(self) -> CRC_DATA {
        unsafe { <CRC_DATA>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - sw read data sync"]
    #[inline(always)]
    pub const fn crc_sync_data(self) -> CRC_SYNC_DATA {
        unsafe { <CRC_SYNC_DATA>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0xfc - Date register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "CFG reg\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "CFG reg"]
pub mod conf;
#[doc = "reserved\n\nRead-write, reset value `0x0800`. Fields: [`R`](debug_conf::R), [`W`](debug_conf::W)."]
pub type DEBUG_CONF = crate::Reg<debug_conf::DEBUG_CONF_SPEC>;
#[doc = "reserved"]
pub mod debug_conf;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key0::R), [`W`](condition_key0::W)."]
pub type CONDITION_KEY0 = crate::Reg<condition_key0::CONDITION_KEY0_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key0;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key1::R), [`W`](condition_key1::W)."]
pub type CONDITION_KEY1 = crate::Reg<condition_key1::CONDITION_KEY1_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key1;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key2::R), [`W`](condition_key2::W)."]
pub type CONDITION_KEY2 = crate::Reg<condition_key2::CONDITION_KEY2_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key2;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key3::R), [`W`](condition_key3::W)."]
pub type CONDITION_KEY3 = crate::Reg<condition_key3::CONDITION_KEY3_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key3;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key4::R), [`W`](condition_key4::W)."]
pub type CONDITION_KEY4 = crate::Reg<condition_key4::CONDITION_KEY4_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key4;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key5::R), [`W`](condition_key5::W)."]
pub type CONDITION_KEY5 = crate::Reg<condition_key5::CONDITION_KEY5_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key5;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key6::R), [`W`](condition_key6::W)."]
pub type CONDITION_KEY6 = crate::Reg<condition_key6::CONDITION_KEY6_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key6;
#[doc = "condition key reg\n\nRead-write, reset value `0`. Fields: [`R`](condition_key7::R), [`W`](condition_key7::W)."]
pub type CONDITION_KEY7 = crate::Reg<condition_key7::CONDITION_KEY7_SPEC>;
#[doc = "condition key reg"]
pub mod condition_key7;
#[doc = "Read only register for error and done\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_ena;
#[doc = "Read only register for error and done\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_raw;
#[doc = "Read only register for error and done\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_clr;
#[doc = "Read only register for error and done\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_st;
#[doc = "arbit cfg\n\nRead-write, reset value `0`. Fields: [`R`](arbit_cfg::R), [`W`](arbit_cfg::W)."]
pub type ARBIT_CFG = crate::Reg<arbit_cfg::ARBIT_CFG_SPEC>;
#[doc = "arbit cfg"]
pub mod arbit_cfg;
#[doc = "sw read random reg\n\nRead-only, reset value `0`. Fields: [`R`](sw_read::R)."]
pub type SW_READ = crate::Reg<sw_read::SW_READ_SPEC>;
#[doc = "sw read random reg"]
pub mod sw_read;
#[doc = "sw read st reg\n\nRead-write, reset value `0`. Fields: [`R`](sw_read_st::R), [`W`](sw_read_st::W)."]
pub type SW_READ_ST = crate::Reg<sw_read_st::SW_READ_ST_SPEC>;
#[doc = "sw read st reg"]
pub mod sw_read_st;
#[doc = "sw read data\n\nRead-only, reset value `0`. Fields: [`R`](crc_data::R)."]
pub type CRC_DATA = crate::Reg<crc_data::CRC_DATA_SPEC>;
#[doc = "sw read data"]
pub mod crc_data;
#[doc = "sw read data sync\n\nRead-only, reset value `0`. Fields: [`R`](crc_sync_data::R)."]
pub type CRC_SYNC_DATA = crate::Reg<crc_sync_data::CRC_SYNC_DATA_SPEC>;
#[doc = "sw read data sync"]
pub mod crc_sync_data;
#[doc = "Date register.\n\nRead-write, reset value `0x0025_0730`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Date register."]
pub mod date;
