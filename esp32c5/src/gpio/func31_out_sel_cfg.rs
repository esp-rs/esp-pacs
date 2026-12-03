#[doc = "Register `FUNC31_OUT_SEL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FUNC31_OUT_SEL_CFG` writer"]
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
    #[doc = "Bits 0:8 - Configures to select a signal 0 (0 <= 0 < 256) from 256 peripheral signals to be output from GPIO0.\\\\ 0: Select signal 0\\\\ 1: Select signal 1\\\\ ......\\\\ 254: Select signal 254\\\\ 255: Select signal 255\\\\ Or\\\\ 256: Bit 0 of GPIO_OUT_REG and GPIO_ENABLE_REG are selected as the output value and output enable. For the detailed signal list, see Table <a href=tab:iomuxgpio-periph-signals-via-gpio-matrix\">link</a>. \""]
    #[inline(always)]
    pub fn out_sel(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - Configures whether or not to invert the output value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures to select the source of output enable signal.\\\\ 0: Use output enable signal from peripheral.\\\\ 1: Force the output enable signal to be sourced from bit 10 of GPIO_ENABLE_REG. \\\\"]
    #[inline(always)]
    pub fn oen_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures whether or not to invert the output enable signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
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
    #[doc = "Bits 0:8 - Configures to select a signal 0 (0 <= 0 < 256) from 256 peripheral signals to be output from GPIO0.\\\\ 0: Select signal 0\\\\ 1: Select signal 1\\\\ ......\\\\ 254: Select signal 254\\\\ 255: Select signal 255\\\\ Or\\\\ 256: Bit 0 of GPIO_OUT_REG and GPIO_ENABLE_REG are selected as the output value and output enable. For the detailed signal list, see Table <a href=tab:iomuxgpio-periph-signals-via-gpio-matrix\">link</a>. \""]
    #[inline(always)]
    pub fn out_sel(&mut self) -> crate::FieldWriter<'_, FUNC31_OUT_SEL_CFG_SPEC, 9, u16> {
        <crate::FieldWriter<'_, FUNC31_OUT_SEL_CFG_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - Configures whether or not to invert the output value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn inv_sel(&mut self) -> crate::BitWriter<'_, FUNC31_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC31_OUT_SEL_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures to select the source of output enable signal.\\\\ 0: Use output enable signal from peripheral.\\\\ 1: Force the output enable signal to be sourced from bit 10 of GPIO_ENABLE_REG. \\\\"]
    #[inline(always)]
    pub fn oen_sel(&mut self) -> crate::BitWriter<'_, FUNC31_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC31_OUT_SEL_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to invert the output enable signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn oen_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC31_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC31_OUT_SEL_CFG_SPEC>>::new(self, 11)
    }
}
#[doc = "`FUNC31_OUT_SEL_CFG` register"]
pub struct FUNC31_OUT_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC31_OUT_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
