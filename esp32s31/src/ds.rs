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
    #[doc = "0x00..0x200 - memory that stores Y"]
    #[inline(always)]
    pub const fn y_mem(self, n: usize) -> Y_MEM {
        #[allow(clippy::no_effect)]
        [(); 512][n];
        unsafe { <Y_MEM>::from_ptr(self.ptr.wrapping_add(0 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x200 - memory that stores Y"]
    #[inline(always)]
    pub fn y_mem_iter(self) -> crate::ArrayIter<Y_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 1, 512) }
    }
    #[doc = "0x200..0x400 - memory that stores M"]
    #[inline(always)]
    pub const fn m_mem(self, n: usize) -> M_MEM {
        #[allow(clippy::no_effect)]
        [(); 512][n];
        unsafe { <M_MEM>::from_ptr(self.ptr.wrapping_add(512 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x400 - memory that stores M"]
    #[inline(always)]
    pub fn m_mem_iter(self) -> crate::ArrayIter<M_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(512), 1, 512) }
    }
    #[doc = "0x400..0x600 - memory that stores Rb"]
    #[inline(always)]
    pub const fn rb_mem(self, n: usize) -> RB_MEM {
        #[allow(clippy::no_effect)]
        [(); 512][n];
        unsafe { <RB_MEM>::from_ptr(self.ptr.wrapping_add(1024 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x400..0x600 - memory that stores Rb"]
    #[inline(always)]
    pub fn rb_mem_iter(self) -> crate::ArrayIter<RB_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1024), 1, 512) }
    }
    #[doc = "0x600..0x630 - memory that stores BOX"]
    #[inline(always)]
    pub const fn box_mem(self, n: usize) -> BOX_MEM {
        #[allow(clippy::no_effect)]
        [(); 48][n];
        unsafe { <BOX_MEM>::from_ptr(self.ptr.wrapping_add(1536 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x600..0x630 - memory that stores BOX"]
    #[inline(always)]
    pub fn box_mem_iter(self) -> crate::ArrayIter<BOX_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1536), 1, 48) }
    }
    #[doc = "0x630..0x640 - memory that stores IV"]
    #[inline(always)]
    pub const fn iv_mem(self, n: usize) -> IV_MEM {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <IV_MEM>::from_ptr(self.ptr.wrapping_add(1584 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x630..0x640 - memory that stores IV"]
    #[inline(always)]
    pub fn iv_mem_iter(self) -> crate::ArrayIter<IV_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1584), 1, 16) }
    }
    #[doc = "0x800..0xa00 - memory that stores X"]
    #[inline(always)]
    pub const fn x_mem(self, n: usize) -> X_MEM {
        #[allow(clippy::no_effect)]
        [(); 512][n];
        unsafe { <X_MEM>::from_ptr(self.ptr.wrapping_add(2048 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x800..0xa00 - memory that stores X"]
    #[inline(always)]
    pub fn x_mem_iter(self) -> crate::ArrayIter<X_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2048), 1, 512) }
    }
    #[doc = "0xa00..0xc00 - memory that stores Z"]
    #[inline(always)]
    pub const fn z_mem(self, n: usize) -> Z_MEM {
        #[allow(clippy::no_effect)]
        [(); 512][n];
        unsafe { <Z_MEM>::from_ptr(self.ptr.wrapping_add(2560 + n * 1).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa00..0xc00 - memory that stores Z"]
    #[inline(always)]
    pub fn z_mem_iter(self) -> crate::ArrayIter<Z_MEM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2560), 1, 512) }
    }
    #[doc = "0xe00 - Activates the DS module"]
    #[inline(always)]
    pub const fn set_start(self) -> SET_START {
        unsafe { <SET_START>::from_ptr(self.ptr.wrapping_add(3584).cast()) }
    }
    #[doc = "0xe04 - DS continue control register"]
    #[inline(always)]
    pub const fn set_continue(self) -> SET_CONTINUE {
        unsafe { <SET_CONTINUE>::from_ptr(self.ptr.wrapping_add(3588).cast()) }
    }
    #[doc = "0xe08 - Ends DS operation"]
    #[inline(always)]
    pub const fn set_finish(self) -> SET_FINISH {
        unsafe { <SET_FINISH>::from_ptr(self.ptr.wrapping_add(3592).cast()) }
    }
    #[doc = "0xe0c - Status of the DS module"]
    #[inline(always)]
    pub const fn query_busy(self) -> QUERY_BUSY {
        unsafe { <QUERY_BUSY>::from_ptr(self.ptr.wrapping_add(3596).cast()) }
    }
    #[doc = "0xe10 - Checks the reason why \\begin{math}DS_KEY\\end{math} is not ready"]
    #[inline(always)]
    pub const fn query_key_wrong(self) -> QUERY_KEY_WRONG {
        unsafe { <QUERY_KEY_WRONG>::from_ptr(self.ptr.wrapping_add(3600).cast()) }
    }
    #[doc = "0xe14 - Queries DS check result"]
    #[inline(always)]
    pub const fn query_check(self) -> QUERY_CHECK {
        unsafe { <QUERY_CHECK>::from_ptr(self.ptr.wrapping_add(3604).cast()) }
    }
    #[doc = "0xe18 - DS configure key source register"]
    #[inline(always)]
    pub const fn static_(self) -> STATIC {
        unsafe { <STATIC>::from_ptr(self.ptr.wrapping_add(3608).cast()) }
    }
    #[doc = "0xe20 - DS version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(3616).cast()) }
    }
    #[doc = "0xe24 - DS timeout limit configurate register"]
    #[inline(always)]
    pub const fn timeout_limit(self) -> TIMEOUT_LIMIT {
        unsafe { <TIMEOUT_LIMIT>::from_ptr(self.ptr.wrapping_add(3620).cast()) }
    }
}
#[doc = "memory that stores Y\n\nRead-write, reset value `0`. Fields: [`R`](y_mem::R), [`W`](y_mem::W)."]
pub type Y_MEM = crate::Reg<y_mem::Y_MEM_SPEC>;
#[doc = "memory that stores Y"]
pub mod y_mem;
#[doc = "memory that stores M\n\nRead-write, reset value `0`. Fields: [`R`](m_mem::R), [`W`](m_mem::W)."]
pub type M_MEM = crate::Reg<m_mem::M_MEM_SPEC>;
#[doc = "memory that stores M"]
pub mod m_mem;
#[doc = "memory that stores Rb\n\nRead-write, reset value `0`. Fields: [`R`](rb_mem::R), [`W`](rb_mem::W)."]
pub type RB_MEM = crate::Reg<rb_mem::RB_MEM_SPEC>;
#[doc = "memory that stores Rb"]
pub mod rb_mem;
#[doc = "memory that stores BOX\n\nRead-write, reset value `0`. Fields: [`R`](box_mem::R), [`W`](box_mem::W)."]
pub type BOX_MEM = crate::Reg<box_mem::BOX_MEM_SPEC>;
#[doc = "memory that stores BOX"]
pub mod box_mem;
#[doc = "memory that stores IV\n\nRead-write, reset value `0`. Fields: [`R`](iv_mem::R), [`W`](iv_mem::W)."]
pub type IV_MEM = crate::Reg<iv_mem::IV_MEM_SPEC>;
#[doc = "memory that stores IV"]
pub mod iv_mem;
#[doc = "memory that stores X\n\nRead-write, reset value `0`. Fields: [`R`](x_mem::R), [`W`](x_mem::W)."]
pub type X_MEM = crate::Reg<x_mem::X_MEM_SPEC>;
#[doc = "memory that stores X"]
pub mod x_mem;
#[doc = "memory that stores Z\n\nRead-write, reset value `0`. Fields: [`R`](z_mem::R), [`W`](z_mem::W)."]
pub type Z_MEM = crate::Reg<z_mem::Z_MEM_SPEC>;
#[doc = "memory that stores Z"]
pub mod z_mem;
#[doc = "Activates the DS module\n\nWrite-only, reset value `0`. Fields: [`W`](set_start::W)."]
pub type SET_START = crate::Reg<set_start::SET_START_SPEC>;
#[doc = "Activates the DS module"]
pub mod set_start;
#[doc = "DS continue control register\n\nWrite-only, reset value `0`. Fields: [`W`](set_continue::W)."]
pub type SET_CONTINUE = crate::Reg<set_continue::SET_CONTINUE_SPEC>;
#[doc = "DS continue control register"]
pub mod set_continue;
#[doc = "Ends DS operation\n\nWrite-only, reset value `0`. Fields: [`W`](set_finish::W)."]
pub type SET_FINISH = crate::Reg<set_finish::SET_FINISH_SPEC>;
#[doc = "Ends DS operation"]
pub mod set_finish;
#[doc = "Status of the DS module\n\nRead-only, reset value `0`. Fields: [`R`](query_busy::R)."]
pub type QUERY_BUSY = crate::Reg<query_busy::QUERY_BUSY_SPEC>;
#[doc = "Status of the DS module"]
pub mod query_busy;
#[doc = "Checks the reason why \\begin{math}DS_KEY\\end{math} is not ready\n\nRead-only, reset value `0`. Fields: [`R`](query_key_wrong::R)."]
pub type QUERY_KEY_WRONG = crate::Reg<query_key_wrong::QUERY_KEY_WRONG_SPEC>;
#[doc = "Checks the reason why \\begin{math}DS_KEY\\end{math} is not ready"]
pub mod query_key_wrong;
#[doc = "Queries DS check result\n\nRead-only, reset value `0`. Fields: [`R`](query_check::R)."]
pub type QUERY_CHECK = crate::Reg<query_check::QUERY_CHECK_SPEC>;
#[doc = "Queries DS check result"]
pub mod query_check;
#[doc = "DS configure key source register\n\nRead-write, reset value `0`. Fields: [`R`](static_::R), [`W`](static_::W)."]
pub type STATIC = crate::Reg<static_::STATIC_SPEC>;
#[doc = "DS configure key source register"]
pub mod static_;
#[doc = "DS version control register\n\nRead-write, reset value `0x2025_0819`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "DS version control register"]
pub mod date;
#[doc = "DS timeout limit configurate register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](timeout_limit::R), [`W`](timeout_limit::W)."]
pub type TIMEOUT_LIMIT = crate::Reg<timeout_limit::TIMEOUT_LIMIT_SPEC>;
#[doc = "DS timeout limit configurate register"]
pub mod timeout_limit;
