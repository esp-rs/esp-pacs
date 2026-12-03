#[doc = "Register `CH%s_RX_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:8 - Represents the memory address offset when receiver of channel %s is using the RAM."]
    #[inline(always)]
    pub fn mem_waddr_ex(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 12:20 - Represents the memory address offset when reads RAM over APB bus."]
    #[inline(always)]
    pub fn apb_mem_raddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x01ff) as u16)
    }
    #[doc = "Bits 22:24 - Represents the FSM status of channel %s."]
    #[inline(always)]
    pub fn state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bit 25 - Represents whether the ownership of memory block is wrong. \\\\ 0: The ownership of memory block is correct\\\\ 1: The ownership of memory block is wrong\\\\"]
    #[inline(always)]
    pub fn mem_owner_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents whether the receiver receives more data than the memory can fit. \\\\ 0: The receiver does not receive more data than the memory can fit\\\\ 1: The receiver receives more data than the memory can fit\\\\"]
    #[inline(always)]
    pub fn mem_full(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Represents whether the offset address exceeds memory size (overflows) when reads RAM via APB bus. \\\\ 0: Not exceed\\\\ 1: Exceed\\\\"]
    #[inline(always)]
    pub fn apb_mem_rd_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
#[doc = "`CH%s_RX_STATUS` register"]
pub struct CH_RX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CH_RX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
