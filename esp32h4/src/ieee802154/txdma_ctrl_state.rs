#[doc = "Register `TXDMA_CTRL_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TXDMA_CTRL_STATE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn txdma_water_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn txdma_len_err_flush(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn txdma_fill_entry(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn txdma_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 24:30"]
    #[inline(always)]
    pub fn txdma_fetch_byte_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn txdma_water_level(&mut self) -> crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 3> {
        <crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn txdma_len_err_flush(&mut self) -> crate::BitWriter<'_, TXDMA_CTRL_STATE_SPEC> {
        <crate::BitWriter<'_, TXDMA_CTRL_STATE_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn txdma_fill_entry(&mut self) -> crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 3> {
        <crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn txdma_state(&mut self) -> crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 5> {
        <crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 5>>::new(self, 16)
    }
    #[doc = "Bits 24:30"]
    #[inline(always)]
    pub fn txdma_fetch_byte_cnt(&mut self) -> crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 7> {
        <crate::FieldWriter<'_, TXDMA_CTRL_STATE_SPEC, 7>>::new(self, 24)
    }
}
#[doc = "`TXDMA_CTRL_STATE` register"]
pub struct TXDMA_CTRL_STATE_SPEC;
unsafe impl crate::RegisterSpec for TXDMA_CTRL_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
