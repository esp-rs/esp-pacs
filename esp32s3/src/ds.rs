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
    #[doc = "0x00..0x630 - Memory C"]
    #[inline(always)]
    pub const fn c_mem(self, n: usize) -> C_MEM {
        #[allow(clippy::no_effect)]
        [(); 396][n];
        unsafe { <C_MEM>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x630 - Memory C"]
    #[inline(always)]
    pub fn c_mem_iter(self) -> crate::ArrayIter<C_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 396) }
    }
    #[doc = "0x630..0x640 - IV block data"]
    #[inline(always)]
    pub const fn iv_(self, n: usize) -> IV_ {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <IV_>::from_ptr(self.ptr.wrapping_add(1584 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x630..0x640 - IV block data"]
    #[inline(always)]
    pub fn iv__iter(self) -> crate::ArrayIter<IV_> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1584), 4, 4) }
    }
    #[doc = "0x800..0xa00 - Memory X"]
    #[inline(always)]
    pub const fn x_mem(self, n: usize) -> X_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <X_MEM>::from_ptr(self.ptr.wrapping_add(2048 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x800..0xa00 - Memory X"]
    #[inline(always)]
    pub fn x_mem_iter(self) -> crate::ArrayIter<X_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2048), 4, 128) }
    }
    #[doc = "0xa00..0xc00 - Memory Z"]
    #[inline(always)]
    pub const fn z_mem(self, n: usize) -> Z_MEM {
        #[allow(clippy::no_effect)]
        [(); 128][n];
        unsafe { <Z_MEM>::from_ptr(self.ptr.wrapping_add(2560 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa00..0xc00 - Memory Z"]
    #[inline(always)]
    pub fn z_mem_iter(self) -> crate::ArrayIter<Z_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2560), 4, 128) }
    }
    #[doc = "0xe00 - Activates the DS peripheral"]
    #[inline(always)]
    pub const fn set_start(self) -> SET_START {
        unsafe { <SET_START>::from_ptr(self.ptr.wrapping_add(3584).cast()) }
    }
    #[doc = "0xe04 - Starts DS operation"]
    #[inline(always)]
    pub const fn set_me(self) -> SET_ME {
        unsafe { <SET_ME>::from_ptr(self.ptr.wrapping_add(3588).cast()) }
    }
    #[doc = "0xe08 - Ends DS operation"]
    #[inline(always)]
    pub const fn set_finish(self) -> SET_FINISH {
        unsafe { <SET_FINISH>::from_ptr(self.ptr.wrapping_add(3592).cast()) }
    }
    #[doc = "0xe0c - Status of the DS perihperal"]
    #[inline(always)]
    pub const fn query_busy(self) -> QUERY_BUSY {
        unsafe { <QUERY_BUSY>::from_ptr(self.ptr.wrapping_add(3596).cast()) }
    }
    #[doc = "0xe10 - Checks the reason why DS_KEY is not ready"]
    #[inline(always)]
    pub const fn query_key_wrong(self) -> QUERY_KEY_WRONG {
        unsafe { <QUERY_KEY_WRONG>::from_ptr(self.ptr.wrapping_add(3600).cast()) }
    }
    #[doc = "0xe14 - Queries DS check result"]
    #[inline(always)]
    pub const fn query_check(self) -> QUERY_CHECK {
        unsafe { <QUERY_CHECK>::from_ptr(self.ptr.wrapping_add(3604).cast()) }
    }
    #[doc = "0xe20 - DS version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(3616).cast()) }
    }
}
#[doc = "Memory C\n\nRead-write, reset value `0`. Fields: [`R`](c_mem::R), [`W`](c_mem::W)."]
pub type C_MEM = crate::Reg<c_mem::C_MEM_SPEC>;
#[doc = "Memory C"]
pub mod c_mem;
#[doc = "IV block data\n\nRead-write, reset value `0`. Fields: [`R`](iv_::R), [`W`](iv_::W)."]
pub type IV_ = crate::Reg<iv_::IV__SPEC>;
#[doc = "IV block data"]
pub mod iv_;
#[doc = "Memory X\n\nRead-write, reset value `0`. Fields: [`R`](x_mem::R), [`W`](x_mem::W)."]
pub type X_MEM = crate::Reg<x_mem::X_MEM_SPEC>;
#[doc = "Memory X"]
pub mod x_mem;
#[doc = "Memory Z\n\nRead-write, reset value `0`. Fields: [`R`](z_mem::R), [`W`](z_mem::W)."]
pub type Z_MEM = crate::Reg<z_mem::Z_MEM_SPEC>;
#[doc = "Memory Z"]
pub mod z_mem;
#[doc = "Activates the DS peripheral\n\nWrite-only, reset value `0`. Fields: [`W`](set_start::W)."]
pub type SET_START = crate::Reg<set_start::SET_START_SPEC>;
#[doc = "Activates the DS peripheral"]
pub mod set_start;
#[doc = "Starts DS operation\n\nWrite-only, reset value `0`. Fields: [`W`](set_me::W)."]
pub type SET_ME = crate::Reg<set_me::SET_ME_SPEC>;
#[doc = "Starts DS operation"]
pub mod set_me;
#[doc = "Ends DS operation\n\nWrite-only, reset value `0`. Fields: [`W`](set_finish::W)."]
pub type SET_FINISH = crate::Reg<set_finish::SET_FINISH_SPEC>;
#[doc = "Ends DS operation"]
pub mod set_finish;
#[doc = "Status of the DS perihperal\n\nRead-only, reset value `0`. Fields: [`R`](query_busy::R)."]
pub type QUERY_BUSY = crate::Reg<query_busy::QUERY_BUSY_SPEC>;
#[doc = "Status of the DS perihperal"]
pub mod query_busy;
#[doc = "Checks the reason why DS_KEY is not ready\n\nRead-only, reset value `0`. Fields: [`R`](query_key_wrong::R)."]
pub type QUERY_KEY_WRONG = crate::Reg<query_key_wrong::QUERY_KEY_WRONG_SPEC>;
#[doc = "Checks the reason why DS_KEY is not ready"]
pub mod query_key_wrong;
#[doc = "Queries DS check result\n\nRead-only, reset value `0`. Fields: [`R`](query_check::R)."]
pub type QUERY_CHECK = crate::Reg<query_check::QUERY_CHECK_SPEC>;
#[doc = "Queries DS check result"]
pub mod query_check;
pub use crate::aes::{date, DATE};
