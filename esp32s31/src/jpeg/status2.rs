#[doc = "Register `STATUS2` reader"]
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
    #[doc = "Bits 0:23 - source pixels fetched from dma"]
    #[inline(always)]
    pub fn source_pixel(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bit 24 - indicate the encoding process for the last mcu of the picture"]
    #[inline(always)]
    pub fn last_block(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - indicate the encoding process for the last block of the picture"]
    #[inline(always)]
    pub fn last_mcu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - indicate the encoding process is at the header of the last block of the picture"]
    #[inline(always)]
    pub fn last_dc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - the jpeg pack_fifo ready signal, high active"]
    #[inline(always)]
    pub fn packfifo_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
#[doc = "`STATUS2` register"]
pub struct STATUS2_SPEC;
unsafe impl crate::RegisterSpec for STATUS2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0800_0000;
}
