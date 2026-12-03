#[doc = "Register `SENSOR_PADS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SENSOR_PADS` writer"]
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
    #[doc = "Bit 4 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense4_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense4_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense4_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:8 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense4_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bit 9 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense3_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense3_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense3_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense3_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense2_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense2_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense2_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense2_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense1_fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense1_slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense1_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense1_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense4_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense3_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense2_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense1_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense4_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense3_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense2_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense1_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 4 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense4_fun_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense4_slp_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense4_slp_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:8 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense4_fun_sel(&mut self) -> crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2> {
        <crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bit 9 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense3_fun_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense3_slp_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense3_slp_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:13 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense3_fun_sel(&mut self) -> crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2> {
        <crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bit 14 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense2_fun_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense2_slp_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense2_slp_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense2_fun_sel(&mut self) -> crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2> {
        <crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - the input enable of the pad"]
    #[inline(always)]
    pub fn sense1_fun_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn sense1_slp_ie(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn sense1_slp_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:23 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn sense1_fun_sel(&mut self) -> crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2> {
        <crate::FieldWriter<'_, SENSOR_PADS_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bit 24 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense4_mux_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense3_mux_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense2_mux_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn sense1_mux_sel(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense4_hold(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense3_hold(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense2_hold(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn sense1_hold(&mut self) -> crate::BitWriter<'_, SENSOR_PADS_SPEC> {
        <crate::BitWriter<'_, SENSOR_PADS_SPEC>>::new(self, 31)
    }
}
#[doc = "`SENSOR_PADS` register"]
pub struct SENSOR_PADS_SPEC;
unsafe impl crate::RegisterSpec for SENSOR_PADS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
