#[doc = "Register `DBUS_PMS_TBL_BOUNDARY0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DBUS_PMS_TBL_BOUNDARY0` writer"]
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
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary0"]
    #[inline(always)]
    pub fn dbus_pms_boundary0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary0"]
    #[inline(always)]
    pub fn dbus_pms_boundary0(
        &mut self,
    ) -> crate::FieldWriter<'_, DBUS_PMS_TBL_BOUNDARY0_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DBUS_PMS_TBL_BOUNDARY0_SPEC, 12, u16>>::new(self, 0)
    }
}
#[doc = "`DBUS_PMS_TBL_BOUNDARY0` register"]
pub struct DBUS_PMS_TBL_BOUNDARY0_SPEC;
unsafe impl crate::RegisterSpec for DBUS_PMS_TBL_BOUNDARY0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
