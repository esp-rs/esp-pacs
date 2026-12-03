#[doc = "Register `VER_ID` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VER_ID` writer"]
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
    #[doc = "Bits 0:31 - This field indicates the controller current release number that is read by an application."]
    #[inline(always)]
    pub fn reg_i3c_mst_ver_id(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - This field indicates the controller current release number that is read by an application."]
    #[inline(always)]
    pub fn reg_i3c_mst_ver_id(&mut self) -> crate::FieldWriter<'_, VER_ID_SPEC, 32, u32> {
        <crate::FieldWriter<'_, VER_ID_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`VER_ID` register"]
pub struct VER_ID_SPEC;
unsafe impl crate::RegisterSpec for VER_ID_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2023_0504;
}
