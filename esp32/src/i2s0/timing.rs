#[doc = "Register `TIMING` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMING` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn tx_bck_in_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn tx_ws_in_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn rx_bck_in_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn rx_ws_in_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn rx_sd_in_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn tx_bck_out_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tx_ws_out_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn tx_sd_out_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn rx_ws_out_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn rx_bck_out_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tx_dsync_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn rx_dsync_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn data_enable_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tx_bck_in_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn tx_bck_in_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn tx_ws_in_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn rx_bck_in_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn rx_ws_in_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn rx_sd_in_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn tx_bck_out_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tx_ws_out_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn tx_sd_out_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn rx_ws_out_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn rx_bck_out_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tx_dsync_sw(&mut self) -> crate::BitWriter<'_, TIMING_SPEC> {
        <crate::BitWriter<'_, TIMING_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn rx_dsync_sw(&mut self) -> crate::BitWriter<'_, TIMING_SPEC> {
        <crate::BitWriter<'_, TIMING_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn data_enable_delay(&mut self) -> crate::FieldWriter<'_, TIMING_SPEC, 2> {
        <crate::FieldWriter<'_, TIMING_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tx_bck_in_inv(&mut self) -> crate::BitWriter<'_, TIMING_SPEC> {
        <crate::BitWriter<'_, TIMING_SPEC>>::new(self, 24)
    }
}
#[doc = "`TIMING` register"]
pub struct TIMING_SPEC;
unsafe impl crate::RegisterSpec for TIMING_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
