#[doc = "Register `NAND_FLASH_CFG_DATA2` reader"]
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
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CFG_DATA4` field.</div>"]
    #[inline(always)]
    pub fn cfg_data(&self, n: u8) -> crate::FieldReader<u16> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader<u16>>::new(((self.bits >> (n * 16)) & 0xffff) as u16)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn cfg_data_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<u16>> {
        crate::FieldArrayIter::new(self.bits, 0, 16, 0xffff, 2)
    }
}
#[doc = "`NAND_FLASH_CFG_DATA2` register"]
pub struct NAND_FLASH_CFG_DATA2_SPEC;
unsafe impl crate::RegisterSpec for NAND_FLASH_CFG_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
