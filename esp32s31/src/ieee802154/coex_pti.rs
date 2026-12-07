#[doc = "Register `COEX_PTI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COEX_PTI` writer"]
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
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn coex_pti(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9"]
    #[inline(always)]
    pub fn coex_ack_pti(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn close_rf_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn ant_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:16"]
    #[inline(always)]
    pub fn hw_tx_ack_ant_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 7) as u8)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn stby_coex_grant_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn coex_pti(&mut self) -> crate::FieldWriter<'_, COEX_PTI_SPEC, 5> {
        <crate::FieldWriter<'_, COEX_PTI_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9"]
    #[inline(always)]
    pub fn coex_ack_pti(&mut self) -> crate::FieldWriter<'_, COEX_PTI_SPEC, 5> {
        <crate::FieldWriter<'_, COEX_PTI_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn close_rf_sel(&mut self) -> crate::BitWriter<'_, COEX_PTI_SPEC> {
        <crate::BitWriter<'_, COEX_PTI_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn ant_mode(&mut self) -> crate::FieldWriter<'_, COEX_PTI_SPEC, 3> {
        <crate::FieldWriter<'_, COEX_PTI_SPEC, 3>>::new(self, 11)
    }
    #[doc = "Bits 14:16"]
    #[inline(always)]
    pub fn hw_tx_ack_ant_mode(&mut self) -> crate::FieldWriter<'_, COEX_PTI_SPEC, 3> {
        <crate::FieldWriter<'_, COEX_PTI_SPEC, 3>>::new(self, 14)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn stby_coex_grant_mask(&mut self) -> crate::BitWriter<'_, COEX_PTI_SPEC> {
        <crate::BitWriter<'_, COEX_PTI_SPEC>>::new(self, 17)
    }
}
#[doc = "`COEX_PTI` register"]
pub struct COEX_PTI_SPEC;
unsafe impl crate::RegisterSpec for COEX_PTI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
