#[doc = "Register `NAND_FLASH_SR_ADDR0` reader"]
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
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `SR_ADDR0` field.</div>"]
    #[inline(always)]
    pub fn sr_addr(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 8)) & 0xff) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn sr_addr_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 0, 8, 0xff, 4)
    }
}
#[doc = "`NAND_FLASH_SR_ADDR0` register"]
pub struct NAND_FLASH_SR_ADDR0_SPEC;
unsafe impl crate::RegisterSpec for NAND_FLASH_SR_ADDR0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
