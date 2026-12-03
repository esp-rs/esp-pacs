#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_4` writer"]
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
    #[doc = "Bits 0:1 - BackUp access usb_device permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_device(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - BackUp access usb_wrap permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_wrap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - BackUp access crypto_peri permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_peri(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - BackUp access crypto_dma permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_dma(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - BackUp access apb_adc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_adc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - BackUp access lcd_cam permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_lcd_cam(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - BackUp access bt_pwr permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt_pwr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - BackUp access usb permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - BackUp access system permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_system(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - BackUp access sensitive permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_sensitive(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - BackUp access interrupt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_interrupt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - BackUp access dma_copy permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_dma_copy(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - BackUp access cache_config permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_cache_config(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - BackUp access ad permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_ad(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - BackUp access dio permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_dio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - BackUp access world_controller permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_world_controller(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - BackUp access usb_device permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_device(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - BackUp access usb_wrap permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_wrap(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - BackUp access crypto_peri permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_peri(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - BackUp access crypto_dma permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_dma(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - BackUp access apb_adc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_adc(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - BackUp access lcd_cam permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_lcd_cam(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - BackUp access bt_pwr permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt_pwr(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - BackUp access usb permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - BackUp access system permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_system(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - BackUp access sensitive permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_sensitive(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - BackUp access interrupt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_interrupt(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - BackUp access dma_copy permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_dma_copy(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - BackUp access cache_config permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_cache_config(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - BackUp access ad permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_ad(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - BackUp access dio permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_dio(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - BackUp access world_controller permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_world_controller(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`BACKUP_BUS_PMS_CONSTRAIN_4` register"]
pub struct BACKUP_BUS_PMS_CONSTRAIN_4_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_CONSTRAIN_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
