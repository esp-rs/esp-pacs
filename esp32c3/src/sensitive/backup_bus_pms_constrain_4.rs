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
    #[doc = "Bits 2:3 - backup_bus_pms_constrain_usb_wrap"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_wrap(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_crypto_peri"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_peri(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_crypto_dma"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_dma(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - backup_bus_pms_constrain_apb_adc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_adc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 12:13 - backup_bus_pms_constrain_bt_pwr"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt_pwr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_usb_device"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_device(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 2:3 - backup_bus_pms_constrain_usb_wrap"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_wrap(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_crypto_peri"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_peri(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_crypto_dma"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_dma(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - backup_bus_pms_constrain_apb_adc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_adc(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 12:13 - backup_bus_pms_constrain_bt_pwr"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt_pwr(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_usb_device"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_device(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_4_SPEC, 2>>::new(self, 14)
    }
}
#[doc = "`BACKUP_BUS_PMS_CONSTRAIN_4` register"]
pub struct BACKUP_BUS_PMS_CONSTRAIN_4_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_CONSTRAIN_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xf3fc;
}
