#[doc = "Register `DEV_ADDR_TABLE11_LOC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEV_ADDR_TABLE11_LOC` writer"]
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
    #[doc = "Bits 0:6 - NA"]
    #[inline(always)]
    pub fn reg_dat_dev11_static_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 16:23 - Device Dynamic Address with parity, The MSB,bit\\[23\\], should be programmed with parity of dynamic address."]
    #[inline(always)]
    pub fn reg_dat_dev11_dynamic_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 29:30 - This field is used to set the Device NACK Retry count for the particular device. If the Device NACK's for the device address, the controller automatically retries the same device until this count expires. If the Slave does not ACK for the mentioned number of retries, then controller generates an error response and move to the Halt state."]
    #[inline(always)]
    pub fn reg_dat_dev11_nack_retry_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - Legacy I2C device or not. This bit should be set to 1 if the device is a legacy I2C device."]
    #[inline(always)]
    pub fn reg_dat_dev11_i2c(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:6 - NA"]
    #[inline(always)]
    pub fn reg_dat_dev11_static_addr(
        &mut self,
    ) -> crate::FieldWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC, 7> {
        <crate::FieldWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - Device Dynamic Address with parity, The MSB,bit\\[23\\], should be programmed with parity of dynamic address."]
    #[inline(always)]
    pub fn reg_dat_dev11_dynamic_addr(
        &mut self,
    ) -> crate::FieldWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC, 8> {
        <crate::FieldWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 29:30 - This field is used to set the Device NACK Retry count for the particular device. If the Device NACK's for the device address, the controller automatically retries the same device until this count expires. If the Slave does not ACK for the mentioned number of retries, then controller generates an error response and move to the Halt state."]
    #[inline(always)]
    pub fn reg_dat_dev11_nack_retry_cnt(
        &mut self,
    ) -> crate::FieldWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC, 2> {
        <crate::FieldWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - Legacy I2C device or not. This bit should be set to 1 if the device is a legacy I2C device."]
    #[inline(always)]
    pub fn reg_dat_dev11_i2c(&mut self) -> crate::BitWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC> {
        <crate::BitWriter<'_, DEV_ADDR_TABLE11_LOC_SPEC>>::new(self, 31)
    }
}
#[doc = "`DEV_ADDR_TABLE11_LOC` register"]
pub struct DEV_ADDR_TABLE11_LOC_SPEC;
unsafe impl crate::RegisterSpec for DEV_ADDR_TABLE11_LOC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
