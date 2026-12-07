#[doc = "Register `FUNC%s_IN_SEL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FUNC%s_IN_SEL_CFG` writer"]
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
    #[doc = "Bits 0:7 - Configures to select a pin from the 63 GPIO pins to connect the input signal %s."]
    #[inline(always)]
    pub fn in_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Configures whether or not to invert the input value. 0: Not invert. 1: Invert."]
    #[inline(always)]
    pub fn in_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to route signals via GPIO matrix. 0: Bypass GPIO matrix. 1: Route via GPIO matrix."]
    #[inline(always)]
    pub fn sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures to select a pin from the 63 GPIO pins to connect the input signal %s."]
    #[inline(always)]
    pub fn in_sel(&mut self) -> crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Configures whether or not to invert the input value. 0: Not invert. 1: Invert."]
    #[inline(always)]
    pub fn in_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to route signals via GPIO matrix. 0: Bypass GPIO matrix. 1: Route via GPIO matrix."]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 9)
    }
}
#[doc = "`FUNC%s_IN_SEL_CFG` register"]
pub struct FUNC_IN_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC_IN_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
