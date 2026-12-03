#[doc = "Register `FUNC%s_OUT_SEL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FUNC%s_OUT_SEL_CFG` writer"]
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
    #[doc = "Bits 0:8 - select one of the 256 output to 40 GPIO"]
    #[inline(always)]
    pub fn out_sel(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - invert the output value if you want to revert the output value setting the value to 1"]
    #[inline(always)]
    pub fn inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - weather using the logical oen signal or not using the value setting by the register"]
    #[inline(always)]
    pub fn oen_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - invert the output enable value if you want to revert the output enable value setting the value to 1"]
    #[inline(always)]
    pub fn oen_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - select one of the 256 output to 40 GPIO"]
    #[inline(always)]
    pub fn out_sel(&mut self) -> crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 9, u16> {
        <crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - invert the output value if you want to revert the output value setting the value to 1"]
    #[inline(always)]
    pub fn inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - weather using the logical oen signal or not using the value setting by the register"]
    #[inline(always)]
    pub fn oen_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - invert the output enable value if you want to revert the output enable value setting the value to 1"]
    #[inline(always)]
    pub fn oen_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 11)
    }
}
#[doc = "`FUNC%s_OUT_SEL_CFG` register"]
pub struct FUNC_OUT_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC_OUT_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
