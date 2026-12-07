#[doc = "Register `CH%s_TX_STATUS` reader"]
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
    #[doc = "Bits 0:8 - Represents the memory address offset when transmitter of channel %s is using the RAM."]
    #[inline(always)]
    pub fn mem_raddr_ex(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:11 - Represents the FSM status of channel %s."]
    #[inline(always)]
    pub fn state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:20 - Represents the memory address offset when writes RAM over APB bus."]
    #[inline(always)]
    pub fn apb_mem_waddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x01ff) as u16)
    }
    #[doc = "Bit 21 - Represents whether the offset address exceeds memory size when reading via APB bus. \\\\ 0: Not exceed\\\\ 1: Exceed\\\\"]
    #[inline(always)]
    pub fn apb_mem_rd_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents whether the TX data size exceeds the memory size and the wrap TX mode is disabled. \\\\ 0: Not exceed\\\\ 1: Exceed\\\\"]
    #[inline(always)]
    pub fn mem_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Represents whether the offset address exceeds memory size (overflows) when writes via APB bus. \\\\ 0: Not exceed\\\\ 1: Exceed\\\\"]
    #[inline(always)]
    pub fn apb_mem_wr_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:31 - Represents the memory address offset when reading RAM over APB bus."]
    #[inline(always)]
    pub fn apb_mem_raddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`CH%s_TX_STATUS` register"]
pub struct CH_TX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CH_TX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
