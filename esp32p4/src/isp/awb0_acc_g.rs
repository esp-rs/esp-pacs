#[doc = "Register `AWB0_ACC_G` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - this field represents accumulate of channel g of all white point of algo0"]
    #[inline(always)]
    pub fn awb0_acc_g(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`AWB0_ACC_G` register"]
pub struct AWB0_ACC_G_SPEC;
unsafe impl crate::RegisterSpec for AWB0_ACC_G_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
