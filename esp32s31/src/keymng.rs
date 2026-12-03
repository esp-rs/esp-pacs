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
    #[doc = "0x04 - Key Manager clock gate control register"]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Key Manager interrupt raw register, valid in level."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Key Manager interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Key Manager interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Key Manager interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Key Manager static configuration register"]
    #[inline(always)]
    pub const fn static_(self) -> STATIC {
        unsafe { <STATIC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Key Manager static configuration locker register"]
    #[inline(always)]
    pub const fn lock(self) -> LOCK {
        unsafe { <LOCK>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Key Manager configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Key Manager control register"]
    #[inline(always)]
    pub const fn start(self) -> START {
        unsafe { <START>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Key Manager state register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Key Manager operation result register"]
    #[inline(always)]
    pub const fn result(self) -> RESULT {
        unsafe { <RESULT>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Key Manager key status register"]
    #[inline(always)]
    pub const fn key_vld(self) -> KEY_VLD {
        unsafe { <KEY_VLD>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Key Manager HUK status register"]
    #[inline(always)]
    pub const fn huk_vld(self) -> HUK_VLD {
        unsafe { <HUK_VLD>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - KEYMNG timeout limit configurate register"]
    #[inline(always)]
    pub const fn timeout_limit(self) -> TIMEOUT_LIMIT {
        unsafe { <TIMEOUT_LIMIT>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100..0x140 - The memory that stores assist key info."]
    #[inline(always)]
    pub const fn assist_info_mem(self, n: usize) -> ASSIST_INFO_MEM {
        #[allow(clippy::no_effect)]
        [(); 64][n];
        unsafe { <ASSIST_INFO_MEM>::from_ptr(self.ptr.wrapping_add(256 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x140 - The memory that stores assist key info."]
    #[inline(always)]
    pub fn assist_info_mem_iter(self) -> crate::ArrayIter<ASSIST_INFO_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 1, 64) }
    }
    #[doc = "0x140..0x180 - The memory that stores public key info."]
    #[inline(always)]
    pub const fn public_info_mem(self, n: usize) -> PUBLIC_INFO_MEM {
        #[allow(clippy::no_effect)]
        [(); 64][n];
        unsafe { <PUBLIC_INFO_MEM>::from_ptr(self.ptr.wrapping_add(320 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x180 - The memory that stores public key info."]
    #[inline(always)]
    pub fn public_info_mem_iter(self) -> crate::ArrayIter<PUBLIC_INFO_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 1, 64) }
    }
    #[doc = "0x180..0x1a0 - The memory that stores software written init key."]
    #[inline(always)]
    pub const fn sw_init_key_mem(self, n: usize) -> SW_INIT_KEY_MEM {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <SW_INIT_KEY_MEM>::from_ptr(self.ptr.wrapping_add(384 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x180..0x1a0 - The memory that stores software written init key."]
    #[inline(always)]
    pub fn sw_init_key_mem_iter(self) -> crate::ArrayIter<SW_INIT_KEY_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(384), 1, 32) }
    }
}
#[doc = "Key Manager clock gate control register\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "Key Manager clock gate control register"]
pub mod clk;
#[doc = "Key Manager interrupt raw register, valid in level.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Key Manager interrupt raw register, valid in level."]
pub mod int_raw;
#[doc = "Key Manager interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Key Manager interrupt status register."]
pub mod int_st;
#[doc = "Key Manager interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Key Manager interrupt enable register."]
pub mod int_ena;
#[doc = "Key Manager interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Key Manager interrupt clear register."]
pub mod int_clr;
#[doc = "Key Manager static configuration register\n\nRead-write, reset value `0x01e0`. Fields: [`R`](static_::R), [`W`](static_::W)."]
pub type STATIC = crate::Reg<static_::STATIC_SPEC>;
#[doc = "Key Manager static configuration register"]
pub mod static_;
#[doc = "Key Manager static configuration locker register\n\nRead-write, reset value `0`. Fields: [`R`](lock::R), [`W`](lock::W)."]
pub type LOCK = crate::Reg<lock::LOCK_SPEC>;
#[doc = "Key Manager static configuration locker register"]
pub mod lock;
#[doc = "Key Manager configuration register\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "Key Manager configuration register"]
pub mod conf;
#[doc = "Key Manager control register\n\nWrite-only, reset value `0`. Fields: [`W`](start::W)."]
pub type START = crate::Reg<start::START_SPEC>;
#[doc = "Key Manager control register"]
pub mod start;
#[doc = "Key Manager state register\n\nRead-only, reset value `0`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "Key Manager state register"]
pub mod state;
#[doc = "Key Manager operation result register\n\nRead-only, reset value `0`. Fields: [`R`](result::R)."]
pub type RESULT = crate::Reg<result::RESULT_SPEC>;
#[doc = "Key Manager operation result register"]
pub mod result;
#[doc = "Key Manager key status register\n\nRead-only, reset value `0`. Fields: [`R`](key_vld::R)."]
pub type KEY_VLD = crate::Reg<key_vld::KEY_VLD_SPEC>;
#[doc = "Key Manager key status register"]
pub mod key_vld;
#[doc = "Key Manager HUK status register\n\nRead-only, reset value `0`. Fields: [`R`](huk_vld::R)."]
pub type HUK_VLD = crate::Reg<huk_vld::HUK_VLD_SPEC>;
#[doc = "Key Manager HUK status register"]
pub mod huk_vld;
#[doc = "KEYMNG timeout limit configurate register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](timeout_limit::R), [`W`](timeout_limit::W)."]
pub type TIMEOUT_LIMIT = crate::Reg<timeout_limit::TIMEOUT_LIMIT_SPEC>;
#[doc = "KEYMNG timeout limit configurate register"]
pub mod timeout_limit;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_8190`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "The memory that stores assist key info.\n\nRead-write, reset value `0`. Fields: [`R`](assist_info_mem::R), [`W`](assist_info_mem::W)."]
pub type ASSIST_INFO_MEM = crate::Reg<assist_info_mem::ASSIST_INFO_MEM_SPEC>;
#[doc = "The memory that stores assist key info."]
pub mod assist_info_mem;
#[doc = "The memory that stores public key info.\n\nRead-write, reset value `0`. Fields: [`R`](public_info_mem::R), [`W`](public_info_mem::W)."]
pub type PUBLIC_INFO_MEM = crate::Reg<public_info_mem::PUBLIC_INFO_MEM_SPEC>;
#[doc = "The memory that stores public key info."]
pub mod public_info_mem;
#[doc = "The memory that stores software written init key.\n\nRead-write, reset value `0`. Fields: [`R`](sw_init_key_mem::R), [`W`](sw_init_key_mem::W)."]
pub type SW_INIT_KEY_MEM = crate::Reg<sw_init_key_mem::SW_INIT_KEY_MEM_SPEC>;
#[doc = "The memory that stores software written init key."]
pub mod sw_init_key_mem;
