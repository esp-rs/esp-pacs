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
    #[doc = "0x00 - Control and configuration registers"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Control and configuration registers"]
    #[inline(always)]
    pub const fn dqt_info(self) -> DQT_INFO {
        unsafe { <DQT_INFO>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Control and configuration registers"]
    #[inline(always)]
    pub const fn pic_size(self) -> PIC_SIZE {
        unsafe { <PIC_SIZE>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Control and configuration registers"]
    #[inline(always)]
    pub const fn extd_config(self) -> EXTD_CONFIG {
        unsafe { <EXTD_CONFIG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Control and configuration registers"]
    #[inline(always)]
    pub const fn t0qnr(self) -> T0QNR {
        unsafe { <T0QNR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Control and configuration registers"]
    #[inline(always)]
    pub const fn t1qnr(self) -> T1QNR {
        unsafe { <T1QNR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Control and configuration registers"]
    #[inline(always)]
    pub const fn t2qnr(self) -> T2QNR {
        unsafe { <T2QNR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Control and configuration registers"]
    #[inline(always)]
    pub const fn t3qnr(self) -> T3QNR {
        unsafe { <T3QNR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Control and configuration registers"]
    #[inline(always)]
    pub const fn decode_conf(self) -> DECODE_CONF {
        unsafe { <DECODE_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24..0x34 - Control and configuration registers"]
    #[inline(always)]
    pub const fn c(self, n: usize) -> C {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <C>::from_ptr(self.ptr.wrapping_add(36 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24..0x34 - Control and configuration registers"]
    #[inline(always)]
    pub fn c_iter(self) -> crate::ArrayIter<C> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(36), 4, 4) }
    }
    #[doc = "0x34 - Control and configuration registers"]
    #[inline(always)]
    pub const fn dht_info(self) -> DHT_INFO {
        unsafe { <DHT_INFO>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Interrupt raw registers"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Interrupt enable registers"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Interrupt status registers"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Interrupt clear registers"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn status0(self) -> STATUS0 {
        unsafe { <STATUS0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Trace and Debug registers"]
    #[inline(always)]
    pub const fn status2(self) -> STATUS2 {
        unsafe { <STATUS2>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn status3(self) -> STATUS3 {
        unsafe { <STATUS3>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn status4(self) -> STATUS4 {
        unsafe { <STATUS4>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_totlen_dc0(self) -> DHT_TOTLEN_DC0 {
        unsafe { <DHT_TOTLEN_DC0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_val_dc0(self) -> DHT_VAL_DC0 {
        unsafe { <DHT_VAL_DC0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_totlen_ac0(self) -> DHT_TOTLEN_AC0 {
        unsafe { <DHT_TOTLEN_AC0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_val_ac0(self) -> DHT_VAL_AC0 {
        unsafe { <DHT_VAL_AC0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_totlen_dc1(self) -> DHT_TOTLEN_DC1 {
        unsafe { <DHT_TOTLEN_DC1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_val_dc1(self) -> DHT_VAL_DC1 {
        unsafe { <DHT_VAL_DC1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_totlen_ac1(self) -> DHT_TOTLEN_AC1 {
        unsafe { <DHT_TOTLEN_AC1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_val_ac1(self) -> DHT_VAL_AC1 {
        unsafe { <DHT_VAL_AC1>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_codemin_dc0(self) -> DHT_CODEMIN_DC0 {
        unsafe { <DHT_CODEMIN_DC0>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_codemin_ac0(self) -> DHT_CODEMIN_AC0 {
        unsafe { <DHT_CODEMIN_AC0>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_codemin_dc1(self) -> DHT_CODEMIN_DC1 {
        unsafe { <DHT_CODEMIN_DC1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn dht_codemin_ac1(self) -> DHT_CODEMIN_AC1 {
        unsafe { <DHT_CODEMIN_AC1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn decoder_status0(self) -> DECODER_STATUS0 {
        unsafe { <DECODER_STATUS0>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Trace and Debug registers"]
    #[inline(always)]
    pub const fn decoder_status1(self) -> DECODER_STATUS1 {
        unsafe { <DECODER_STATUS1>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn decoder_status2(self) -> DECODER_STATUS2 {
        unsafe { <DECODER_STATUS2>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn decoder_status3(self) -> DECODER_STATUS3 {
        unsafe { <DECODER_STATUS3>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn decoder_status4(self) -> DECODER_STATUS4 {
        unsafe { <DECODER_STATUS4>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Trace and Debug registers"]
    #[inline(always)]
    pub const fn decoder_status5(self) -> DECODER_STATUS5 {
        unsafe { <DECODER_STATUS5>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn status5(self) -> STATUS5 {
        unsafe { <STATUS5>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn eco_low(self) -> ECO_LOW {
        unsafe { <ECO_LOW>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn eco_high(self) -> ECO_HIGH {
        unsafe { <ECO_HIGH>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xf8 - Trace and Debug registers"]
    #[inline(always)]
    pub const fn sys(self) -> SYS {
        unsafe { <SYS>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Trace and Debug registers"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x0040_8958`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "Control and configuration registers"]
pub mod config;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x0302_0100`. Fields: [`R`](dqt_info::R), [`W`](dqt_info::W)."]
pub type DQT_INFO = crate::Reg<dqt_info::DQT_INFO_SPEC>;
#[doc = "Control and configuration registers"]
pub mod dqt_info;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x0280_01e0`. Fields: [`R`](pic_size::R), [`W`](pic_size::W)."]
pub type PIC_SIZE = crate::Reg<pic_size::PIC_SIZE_SPEC>;
#[doc = "Control and configuration registers"]
pub mod pic_size;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0`. Fields: [`R`](extd_config::R), [`W`](extd_config::W)."]
pub type EXTD_CONFIG = crate::Reg<extd_config::EXTD_CONFIG_SPEC>;
#[doc = "Control and configuration registers"]
pub mod extd_config;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](t0qnr::W)."]
pub type T0QNR = crate::Reg<t0qnr::T0QNR_SPEC>;
#[doc = "Control and configuration registers"]
pub mod t0qnr;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](t1qnr::W)."]
pub type T1QNR = crate::Reg<t1qnr::T1QNR_SPEC>;
#[doc = "Control and configuration registers"]
pub mod t1qnr;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](t2qnr::W)."]
pub type T2QNR = crate::Reg<t2qnr::T2QNR_SPEC>;
#[doc = "Control and configuration registers"]
pub mod t2qnr;
#[doc = "Control and configuration registers\n\nWrite-only, reset value `0`. Fields: [`W`](t3qnr::W)."]
pub type T3QNR = crate::Reg<t3qnr::T3QNR_SPEC>;
#[doc = "Control and configuration registers"]
pub mod t3qnr;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x5f03_0000`. Fields: [`R`](decode_conf::R), [`W`](decode_conf::W)."]
pub type DECODE_CONF = crate::Reg<decode_conf::DECODE_CONF_SPEC>;
#[doc = "Control and configuration registers"]
pub mod decode_conf;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x1100`. Fields: [`R`](c::R), [`W`](c::W)."]
pub type C = crate::Reg<c::C_SPEC>;
#[doc = "Control and configuration registers"]
pub mod c;
#[doc = "Control and configuration registers\n\nRead-write, reset value `0x1010`. Fields: [`R`](dht_info::R), [`W`](dht_info::W)."]
pub type DHT_INFO = crate::Reg<dht_info::DHT_INFO_SPEC>;
#[doc = "Control and configuration registers"]
pub mod dht_info;
#[doc = "Interrupt raw registers\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt raw registers"]
pub mod int_raw;
#[doc = "Interrupt enable registers\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable registers"]
pub mod int_ena;
#[doc = "Interrupt status registers\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Interrupt status registers"]
pub mod int_st;
#[doc = "Interrupt clear registers\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear registers"]
pub mod int_clr;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](status0::R)."]
pub type STATUS0 = crate::Reg<status0::STATUS0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod status0;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0x0800_0000`. Fields: [`R`](status2::R)."]
pub type STATUS2 = crate::Reg<status2::STATUS2_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod status2;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](status3::R)."]
pub type STATUS3 = crate::Reg<status3::STATUS3_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod status3;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](status4::R)."]
pub type STATUS4 = crate::Reg<status4::STATUS4_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod status4;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_totlen_dc0::W)."]
pub type DHT_TOTLEN_DC0 = crate::Reg<dht_totlen_dc0::DHT_TOTLEN_DC0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_totlen_dc0;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_val_dc0::W)."]
#[doc(alias = "DHT_VAl_DC0")]
pub type DHT_VAL_DC0 = crate::Reg<dht_val_dc0::DHT_VAL_DC0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_val_dc0;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_totlen_ac0::W)."]
pub type DHT_TOTLEN_AC0 = crate::Reg<dht_totlen_ac0::DHT_TOTLEN_AC0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_totlen_ac0;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_val_ac0::W)."]
#[doc(alias = "DHT_VAl_AC0")]
pub type DHT_VAL_AC0 = crate::Reg<dht_val_ac0::DHT_VAL_AC0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_val_ac0;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_totlen_dc1::W)."]
pub type DHT_TOTLEN_DC1 = crate::Reg<dht_totlen_dc1::DHT_TOTLEN_DC1_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_totlen_dc1;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_val_dc1::W)."]
#[doc(alias = "DHT_VAl_DC1")]
pub type DHT_VAL_DC1 = crate::Reg<dht_val_dc1::DHT_VAL_DC1_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_val_dc1;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_totlen_ac1::W)."]
pub type DHT_TOTLEN_AC1 = crate::Reg<dht_totlen_ac1::DHT_TOTLEN_AC1_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_totlen_ac1;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_val_ac1::W)."]
#[doc(alias = "DHT_VAl_AC1")]
pub type DHT_VAL_AC1 = crate::Reg<dht_val_ac1::DHT_VAL_AC1_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_val_ac1;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_codemin_dc0::W)."]
pub type DHT_CODEMIN_DC0 = crate::Reg<dht_codemin_dc0::DHT_CODEMIN_DC0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_codemin_dc0;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_codemin_ac0::W)."]
pub type DHT_CODEMIN_AC0 = crate::Reg<dht_codemin_ac0::DHT_CODEMIN_AC0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_codemin_ac0;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_codemin_dc1::W)."]
pub type DHT_CODEMIN_DC1 = crate::Reg<dht_codemin_dc1::DHT_CODEMIN_DC1_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_codemin_dc1;
#[doc = "Trace and Debug registers\n\nWrite-only, reset value `0`. Fields: [`W`](dht_codemin_ac1::W)."]
pub type DHT_CODEMIN_AC1 = crate::Reg<dht_codemin_ac1::DHT_CODEMIN_AC1_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod dht_codemin_ac1;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](decoder_status0::R)."]
pub type DECODER_STATUS0 = crate::Reg<decoder_status0::DECODER_STATUS0_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod decoder_status0;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](decoder_status1::R)."]
pub type DECODER_STATUS1 = crate::Reg<decoder_status1::DECODER_STATUS1_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod decoder_status1;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](decoder_status2::R)."]
pub type DECODER_STATUS2 = crate::Reg<decoder_status2::DECODER_STATUS2_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod decoder_status2;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](decoder_status3::R)."]
pub type DECODER_STATUS3 = crate::Reg<decoder_status3::DECODER_STATUS3_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod decoder_status3;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](decoder_status4::R)."]
pub type DECODER_STATUS4 = crate::Reg<decoder_status4::DECODER_STATUS4_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod decoder_status4;
#[doc = "Trace and Debug registers\n\nRead-write, reset value `0`. Fields: [`R`](decoder_status5::R), [`W`](decoder_status5::W)."]
pub type DECODER_STATUS5 = crate::Reg<decoder_status5::DECODER_STATUS5_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod decoder_status5;
#[doc = "Trace and Debug registers\n\nRead-only, reset value `0`. Fields: [`R`](status5::R)."]
pub type STATUS5 = crate::Reg<status5::STATUS5_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod status5;
#[doc = "Trace and Debug registers\n\nRead-write, reset value `0`. Fields: [`R`](eco_low::R), [`W`](eco_low::W)."]
pub type ECO_LOW = crate::Reg<eco_low::ECO_LOW_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod eco_low;
#[doc = "Trace and Debug registers\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](eco_high::R), [`W`](eco_high::W)."]
pub type ECO_HIGH = crate::Reg<eco_high::ECO_HIGH_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod eco_high;
#[doc = "Trace and Debug registers\n\nRead-write, reset value `0`. Fields: [`R`](sys::R), [`W`](sys::W)."]
pub type SYS = crate::Reg<sys::SYS_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod sys;
#[doc = "Trace and Debug registers\n\nRead-write, reset value `0x0241_2260`. Fields: [`R`](version::R), [`W`](version::W)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "Trace and Debug registers"]
pub mod version;
