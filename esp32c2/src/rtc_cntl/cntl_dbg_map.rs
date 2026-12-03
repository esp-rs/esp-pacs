#[doc = "Register `CNTL_DBG_MAP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CNTL_DBG_MAP` writer"]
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
    #[doc = "Bit 2 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:11 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_mux_sel(&mut self) -> crate::BitWriter<'_, CNTL_DBG_MAP_SPEC> {
        <crate::BitWriter<'_, CNTL_DBG_MAP_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_mux_sel(&mut self) -> crate::BitWriter<'_, CNTL_DBG_MAP_SPEC> {
        <crate::BitWriter<'_, CNTL_DBG_MAP_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_mux_sel(&mut self) -> crate::BitWriter<'_, CNTL_DBG_MAP_SPEC> {
        <crate::BitWriter<'_, CNTL_DBG_MAP_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_mux_sel(&mut self) -> crate::BitWriter<'_, CNTL_DBG_MAP_SPEC> {
        <crate::BitWriter<'_, CNTL_DBG_MAP_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_mux_sel(&mut self) -> crate::BitWriter<'_, CNTL_DBG_MAP_SPEC> {
        <crate::BitWriter<'_, CNTL_DBG_MAP_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_mux_sel(&mut self) -> crate::BitWriter<'_, CNTL_DBG_MAP_SPEC> {
        <crate::BitWriter<'_, CNTL_DBG_MAP_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:11 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin5_fun_sel(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4> {
        <crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin4_fun_sel(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4> {
        <crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:19 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin3_fun_sel(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4> {
        <crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:23 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin2_fun_sel(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4> {
        <crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bits 24:27 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin1_fun_sel(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4> {
        <crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bits 28:31 - Need add desc"]
    #[inline(always)]
    pub fn gpio_pin0_fun_sel(&mut self) -> crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4> {
        <crate::FieldWriter<'_, CNTL_DBG_MAP_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`CNTL_DBG_MAP` register"]
pub struct CNTL_DBG_MAP_SPEC;
unsafe impl crate::RegisterSpec for CNTL_DBG_MAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
