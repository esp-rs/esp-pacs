#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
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
    #[doc = "0x00 - channel0 event id register"]
    #[inline(always)]
    pub const fn evt_id(self) -> EVT_ID {
        unsafe { <EVT_ID>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - channel0 task id register"]
    #[inline(always)]
    pub const fn task_id(self) -> TASK_ID {
        unsafe { <TASK_ID>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "channel0 event id register\n\nRead-write, reset value `0`. Fields: [`R`](evt_id::R), [`W`](evt_id::W)."]
pub type EVT_ID = crate::Reg<evt_id::EVT_ID_SPEC>;
#[doc = "channel0 event id register"]
pub mod evt_id;
#[doc = "channel0 task id register\n\nRead-write, reset value `0`. Fields: [`R`](task_id::R), [`W`](task_id::W)."]
pub type TASK_ID = crate::Reg<task_id::TASK_ID_SPEC>;
#[doc = "channel0 task id register"]
pub mod task_id;
