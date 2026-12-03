#[doc = "Register `EXT_WAKEUP0_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_WAKEUP0_SEL` writer"]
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
    #[doc = "Bits 0:4 - select LP GPIO 0 ~ 15 to control XTAL"]
    #[inline(always)]
    pub fn reg_xtl_ext_ctr_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - Reserved"]
    #[inline(always)]
    pub fn reg_ext_wakeup0_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - select LP GPIO 0 ~ 15 to control XTAL"]
    #[inline(always)]
    pub fn reg_xtl_ext_ctr_sel(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP0_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, EXT_WAKEUP0_SEL_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - Reserved"]
    #[inline(always)]
    pub fn reg_ext_wakeup0_sel(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP0_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, EXT_WAKEUP0_SEL_SPEC, 5>>::new(self, 5)
    }
}
#[doc = "`EXT_WAKEUP0_SEL` register"]
pub struct EXT_WAKEUP0_SEL_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP0_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
