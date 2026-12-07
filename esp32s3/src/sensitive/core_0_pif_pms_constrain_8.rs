#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_8` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_8` writer"]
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
    #[doc = "Bits 0:1 - Core0 access usb_device permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_usb_device(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Core0 access usb_wrap permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_usb_wrap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Core0 access crypto_peri permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_crypto_peri(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Core0 access crypto_dma permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_crypto_dma(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Core0 access apb_adc permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_apb_adc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Core0 access lcd_cam permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_lcd_cam(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Core0 access bt_pwr permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_bt_pwr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Core0 access usb permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_usb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Core0 access system permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_system(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Core0 access sensitive permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_sensitive(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Core0 access interrupt permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_interrupt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Core0 access dma_copy permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_dma_copy(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - Core0 access cache_config permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_cache_config(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - Core0 access ad permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_ad(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - Core0 access dio permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_dio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Core0 access world_controller permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_world_controller(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Core0 access usb_device permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_usb_device(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Core0 access usb_wrap permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_usb_wrap(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Core0 access crypto_peri permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_crypto_peri(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Core0 access crypto_dma permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_crypto_dma(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Core0 access apb_adc permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_apb_adc(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Core0 access lcd_cam permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_lcd_cam(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Core0 access bt_pwr permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_bt_pwr(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Core0 access usb permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_usb(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Core0 access system permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_system(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - Core0 access sensitive permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_sensitive(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - Core0 access interrupt permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_interrupt(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - Core0 access dma_copy permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_dma_copy(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - Core0 access cache_config permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_cache_config(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - Core0 access ad permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_ad(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - Core0 access dio permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_dio(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - Core0 access world_controller permission in world1."]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_world_1_world_controller(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_0_PIF_PMS_CONSTRAIN_8_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CORE_0_PIF_PMS_CONSTRAIN_8` register"]
pub struct CORE_0_PIF_PMS_CONSTRAIN_8_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_PIF_PMS_CONSTRAIN_8_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
