#[doc = "Register `CNTL_GPIO_WAKEUP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CNTL_GPIO_WAKEUP` writer"]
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
    #[doc = "Bits 0:5 - Need add desc"]
    #[inline(always)]
    pub fn gpio_wakeup_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - Need add desc"]
    #[inline(always)]
    pub fn gpio_wakeup_status_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin_clk_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:13 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:16 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 7) as u8)
    }
    #[doc = "Bits 17:19 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:22 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:25 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 26 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_wakeup_enable(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:5 - Need add desc"]
    #[inline(always)]
    pub fn gpio_wakeup_status(&mut self) -> crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 6> {
        <crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 6 - Need add desc"]
    #[inline(always)]
    pub fn gpio_wakeup_status_clr(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin_clk_gate(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:10 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_int_type(&mut self) -> crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bits 11:13 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_int_type(&mut self) -> crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3>>::new(self, 11)
    }
    #[doc = "Bits 14:16 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_int_type(&mut self) -> crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3>>::new(self, 14)
    }
    #[doc = "Bits 17:19 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_int_type(&mut self) -> crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3>>::new(self, 17)
    }
    #[doc = "Bits 20:22 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_int_type(&mut self) -> crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bits 23:25 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_int_type(&mut self) -> crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3> {
        <crate::FieldWriter<'_, CNTL_GPIO_WAKEUP_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bit 26 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_wakeup_enable(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_wakeup_enable(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_wakeup_enable(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_wakeup_enable(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_wakeup_enable(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_wakeup_enable(&mut self) -> crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC> {
        <crate::BitWriter<'_, CNTL_GPIO_WAKEUP_SPEC>>::new(self, 31)
    }
}
#[doc = "`CNTL_GPIO_WAKEUP` register"]
pub struct CNTL_GPIO_WAKEUP_SPEC;
unsafe impl crate::RegisterSpec for CNTL_GPIO_WAKEUP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
