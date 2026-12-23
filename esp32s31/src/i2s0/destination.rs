#[doc = "Register `DESTINATION` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DESTINATION` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this bit to configure the data destination of i2s rx. 1: ble. 0: gdma.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DESTINATION {
    #[doc = "0: Route data to/from GDMA."]
    Gdma = 0,
    #[doc = "1: Route data to/from Bluetooth (BLE)."]
    Bt   = 1,
}
impl From<DESTINATION> for bool {
    #[inline(always)]
    fn from(variant: DESTINATION) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<DESTINATION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DESTINATION {
        match self.bits {
            false => DESTINATION::Gdma,
            true => DESTINATION::Bt,
        }
    }
    #[doc = "Route data to/from GDMA."]
    #[inline(always)]
    pub fn is_gdma(&self) -> bool {
        *self == DESTINATION::Gdma
    }
    #[doc = "Route data to/from Bluetooth (BLE)."]
    #[inline(always)]
    pub fn is_bt(&self) -> bool {
        *self == DESTINATION::Bt
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, DESTINATION>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Route data to/from GDMA."]
    #[inline(always)]
    pub fn gdma(self) -> &'a mut REG::W {
        self.variant(DESTINATION::Gdma)
    }
    #[doc = "Route data to/from Bluetooth (BLE)."]
    #[inline(always)]
    pub fn bt(self) -> &'a mut REG::W {
        self.variant(DESTINATION::Bt)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to configure the data destination of i2s rx. 1: ble. 0: gdma."]
    #[inline(always)]
    pub fn rx_destination(&self) -> crate::BitReader<DESTINATION> {
        <crate::BitReader<DESTINATION>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to configure the data destination of i2s tx. 1: ble. 0: gdma."]
    #[inline(always)]
    pub fn tx_destination(&self) -> crate::BitReader<DESTINATION> {
        <crate::BitReader<DESTINATION>>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to configure the data destination of i2s rx. 1: ble. 0: gdma."]
    #[inline(always)]
    pub fn rx_destination(&mut self) -> crate::BitWriter<'_, DESTINATION_SPEC, DESTINATION> {
        <crate::BitWriter<'_, DESTINATION_SPEC, DESTINATION>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to configure the data destination of i2s tx. 1: ble. 0: gdma."]
    #[inline(always)]
    pub fn tx_destination(&mut self) -> crate::BitWriter<'_, DESTINATION_SPEC, DESTINATION> {
        <crate::BitWriter<'_, DESTINATION_SPEC, DESTINATION>>::new(self, 1)
    }
}
#[doc = "`DESTINATION` register"]
pub struct DESTINATION_SPEC;
unsafe impl crate::RegisterSpec for DESTINATION_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
