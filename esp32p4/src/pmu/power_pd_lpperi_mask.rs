#[doc = "Register `POWER_PD_LPPERI_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_PD_LPPERI_MASK` writer"]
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
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn xpd_lp_peri_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn pd_lp_peri_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn xpd_lp_peri_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_LPPERI_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_LPPERI_MASK_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn pd_lp_peri_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_LPPERI_MASK_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_LPPERI_MASK_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`POWER_PD_LPPERI_MASK` register"]
pub struct POWER_PD_LPPERI_MASK_SPEC;
unsafe impl crate::RegisterSpec for POWER_PD_LPPERI_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
