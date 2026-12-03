#[doc = "Register `DPA_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPA_CTRL0` writer"]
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
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn sec_dpa_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn sec_dpa_cfg_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn sec_dpa_level(&mut self) -> crate::FieldWriter<'_, DPA_CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, DPA_CTRL0_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn sec_dpa_cfg_sel(&mut self) -> crate::BitWriter<'_, DPA_CTRL0_SPEC> {
        <crate::BitWriter<'_, DPA_CTRL0_SPEC>>::new(self, 2)
    }
}
#[doc = "`DPA_CTRL0` register"]
pub struct DPA_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for DPA_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
