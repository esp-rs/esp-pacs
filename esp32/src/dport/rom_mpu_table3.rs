#[doc = "Register `ROM_MPU_TABLE3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ROM_MPU_TABLE3` writer"]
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
    pub fn rom_mpu_table3(&self) -> crate::FieldReader {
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
    pub fn rom_mpu_table3(&mut self) -> crate::FieldWriter<'_, ROM_MPU_TABLE3_SPEC, 2> {
        <crate::FieldWriter<'_, ROM_MPU_TABLE3_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`ROM_MPU_TABLE3` register"]
pub struct ROM_MPU_TABLE3_SPEC;
unsafe impl crate::RegisterSpec for ROM_MPU_TABLE3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
