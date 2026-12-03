#[doc = "Register `AHBLITE_MPU_TABLE_BT_BUFFER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHBLITE_MPU_TABLE_BT_BUFFER` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn btbuffer_access_grant_config(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn btbuffer_access_grant_config(
        &mut self,
    ) -> crate::FieldWriter<'_, AHBLITE_MPU_TABLE_BT_BUFFER_SPEC, 6> {
        <crate::FieldWriter<'_, AHBLITE_MPU_TABLE_BT_BUFFER_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`AHBLITE_MPU_TABLE_BT_BUFFER` register"]
pub struct AHBLITE_MPU_TABLE_BT_BUFFER_SPEC;
unsafe impl crate::RegisterSpec for AHBLITE_MPU_TABLE_BT_BUFFER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
