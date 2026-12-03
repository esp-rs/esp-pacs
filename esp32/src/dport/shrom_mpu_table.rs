#[doc = "Register `SHROM_MPU_TABLE%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SHROM_MPU_TABLE%s` writer"]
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
    pub fn shrom_mpu_table0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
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
    pub fn shrom_mpu_table0(&mut self) -> crate::FieldWriter<'_, SHROM_MPU_TABLE_SPEC, 2> {
        <crate::FieldWriter<'_, SHROM_MPU_TABLE_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`SHROM_MPU_TABLE%s` register"]
pub struct SHROM_MPU_TABLE_SPEC;
unsafe impl crate::RegisterSpec for SHROM_MPU_TABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
