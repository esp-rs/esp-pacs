#[doc = "Register `XTAL_32P_PAD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTAL_32P_PAD` writer"]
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
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn x32p_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - output enable in sleep mode."]
    #[inline(always)]
    pub fn x32p_slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - input enable in sleep mode."]
    #[inline(always)]
    pub fn x32p_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 1: enable sleep mode. 0: no sleep mode."]
    #[inline(always)]
    pub fn x32p_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn x32p_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO. 0: use digital GPIO."]
    #[inline(always)]
    pub fn x32p_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn x32p_rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn x32p_rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn x32p_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn x32p_fun_ie(&mut self) -> crate::BitWriter<'_, XTAL_32P_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32P_PAD_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - output enable in sleep mode."]
    #[inline(always)]
    pub fn x32p_slp_oe(&mut self) -> crate::BitWriter<'_, XTAL_32P_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32P_PAD_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - input enable in sleep mode."]
    #[inline(always)]
    pub fn x32p_slp_ie(&mut self) -> crate::BitWriter<'_, XTAL_32P_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32P_PAD_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: enable sleep mode. 0: no sleep mode."]
    #[inline(always)]
    pub fn x32p_slp_sel(&mut self) -> crate::BitWriter<'_, XTAL_32P_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32P_PAD_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn x32p_fun_sel(&mut self) -> crate::FieldWriter<'_, XTAL_32P_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, XTAL_32P_PAD_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO. 0: use digital GPIO."]
    #[inline(always)]
    pub fn x32p_mux_sel(&mut self) -> crate::BitWriter<'_, XTAL_32P_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32P_PAD_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn x32p_rue(&mut self) -> crate::BitWriter<'_, XTAL_32P_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32P_PAD_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn x32p_rde(&mut self) -> crate::BitWriter<'_, XTAL_32P_PAD_SPEC> {
        <crate::BitWriter<'_, XTAL_32P_PAD_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn x32p_drv(&mut self) -> crate::FieldWriter<'_, XTAL_32P_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, XTAL_32P_PAD_SPEC, 2>>::new(self, 29)
    }
}
#[doc = "`XTAL_32P_PAD` register"]
pub struct XTAL_32P_PAD_SPEC;
unsafe impl crate::RegisterSpec for XTAL_32P_PAD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
