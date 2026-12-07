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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn coex_pti(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn coex_ack_pti(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn close_rf_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn coex_pti(&mut self) -> crate::FieldWriter<'_, COEX_PTI_SPEC, 4> {
        <crate::FieldWriter<'_, COEX_PTI_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn coex_ack_pti(&mut self) -> crate::FieldWriter<'_, COEX_PTI_SPEC, 4> {
        <crate::FieldWriter<'_, COEX_PTI_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn close_rf_sel(&mut self) -> crate::BitWriter<'_, COEX_PTI_SPEC> {
        <crate::BitWriter<'_, COEX_PTI_SPEC>>::new(self, 8)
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
