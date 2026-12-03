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
    #[doc = "Bits 0:5 - Selection control for peripheral input signal m, selects a pad from the 54 GPIO matrix pads to connect this input signal. Or selects 0x38 for a constantly high input or 0x3C for a constantly low input."]
    #[inline(always)]
    pub fn in_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - Invert the input value. 1: invert enabled; 0: invert disabled."]
    #[inline(always)]
    pub fn in_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Bypass GPIO matrix. 1: route signals via GPIO matrix, 0: connect signals directly to peripheral configured in IO_MUX."]
    #[inline(always)]
    pub fn sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Selection control for peripheral input signal m, selects a pad from the 54 GPIO matrix pads to connect this input signal. Or selects 0x38 for a constantly high input or 0x3C for a constantly low input."]
    #[inline(always)]
    pub fn in_sel(&mut self) -> crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 6> {
        <crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 6 - Invert the input value. 1: invert enabled; 0: invert disabled."]
    #[inline(always)]
    pub fn in_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Bypass GPIO matrix. 1: route signals via GPIO matrix, 0: connect signals directly to peripheral configured in IO_MUX."]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 7)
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
