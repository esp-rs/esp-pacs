#[doc = "Register `CORE_TIMEOUT_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_TIMEOUT_INT_RAW` writer"]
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
    #[doc = "Bit 0 - the raw interrupt status of hp core0 ahb timeout"]
    #[inline(always)]
    pub fn core0_ahb_timeout_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - the raw interrupt status of hp core1 ahb timeout"]
    #[inline(always)]
    pub fn core1_ahb_timeout_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - the raw interrupt status of hp core0 ibus timeout"]
    #[inline(always)]
    pub fn core0_ibus_timeout_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - the raw interrupt status of hp core1 ibus timeout"]
    #[inline(always)]
    pub fn core1_ibus_timeout_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - the raw interrupt status of hp core0 dbus timeout"]
    #[inline(always)]
    pub fn core0_dbus_timeout_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - the raw interrupt status of hp core1 dbus timeout"]
    #[inline(always)]
    pub fn core1_dbus_timeout_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - the raw interrupt status of hp core0 ahb timeout"]
    #[inline(always)]
    pub fn core0_ahb_timeout_int_raw(&mut self) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - the raw interrupt status of hp core1 ahb timeout"]
    #[inline(always)]
    pub fn core1_ahb_timeout_int_raw(&mut self) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - the raw interrupt status of hp core0 ibus timeout"]
    #[inline(always)]
    pub fn core0_ibus_timeout_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - the raw interrupt status of hp core1 ibus timeout"]
    #[inline(always)]
    pub fn core1_ibus_timeout_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - the raw interrupt status of hp core0 dbus timeout"]
    #[inline(always)]
    pub fn core0_dbus_timeout_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - the raw interrupt status of hp core1 dbus timeout"]
    #[inline(always)]
    pub fn core1_dbus_timeout_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_RAW_SPEC>>::new(self, 5)
    }
}
#[doc = "`CORE_TIMEOUT_INT_RAW` register"]
pub struct CORE_TIMEOUT_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for CORE_TIMEOUT_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
