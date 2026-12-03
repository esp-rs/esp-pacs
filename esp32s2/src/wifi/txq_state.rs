#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "State of transmission queues"]
pub struct TXQ_STATE {
    ptr: *mut u8,
}
unsafe impl Send for TXQ_STATE {}
unsafe impl crate::FromPtr for TXQ_STATE {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl TXQ_STATE {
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
    #[doc = "0x00 - Clear the error status of a slot"]
    #[inline(always)]
    pub const fn tx_error_clear(self) -> TX_ERROR_CLEAR {
        unsafe { <TX_ERROR_CLEAR>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Error status of a slot"]
    #[inline(always)]
    pub const fn tx_error_status(self) -> TX_ERROR_STATUS {
        unsafe { <TX_ERROR_STATUS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Clear the completion status of a slot"]
    #[inline(always)]
    pub const fn tx_complete_clear(self) -> TX_COMPLETE_CLEAR {
        unsafe { <TX_COMPLETE_CLEAR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Completion status of a slot"]
    #[inline(always)]
    pub const fn tx_complete_status(self) -> TX_COMPLETE_STATUS {
        unsafe { <TX_COMPLETE_STATUS>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "Clear the error status of a slot\n\nRead-write, reset value `0`. Fields: [`R`](tx_error_clear::R), [`W`](tx_error_clear::W)."]
pub type TX_ERROR_CLEAR = crate::Reg<tx_error_clear::TX_ERROR_CLEAR_SPEC>;
#[doc = "Clear the error status of a slot"]
pub mod tx_error_clear;
#[doc = "Error status of a slot\n\nRead-write, reset value `0`. Fields: [`R`](tx_error_status::R), [`W`](tx_error_status::W)."]
pub type TX_ERROR_STATUS = crate::Reg<tx_error_status::TX_ERROR_STATUS_SPEC>;
#[doc = "Error status of a slot"]
pub mod tx_error_status;
#[doc = "Clear the completion status of a slot\n\nRead-write, reset value `0`. Fields: [`R`](tx_complete_clear::R), [`W`](tx_complete_clear::W)."]
pub type TX_COMPLETE_CLEAR = crate::Reg<tx_complete_clear::TX_COMPLETE_CLEAR_SPEC>;
#[doc = "Clear the completion status of a slot"]
pub mod tx_complete_clear;
#[doc = "Completion status of a slot\n\nRead-write, reset value `0`. Fields: [`R`](tx_complete_status::R), [`W`](tx_complete_status::W)."]
pub type TX_COMPLETE_STATUS = crate::Reg<tx_complete_status::TX_COMPLETE_STATUS_SPEC>;
#[doc = "Completion status of a slot"]
pub mod tx_complete_status;
