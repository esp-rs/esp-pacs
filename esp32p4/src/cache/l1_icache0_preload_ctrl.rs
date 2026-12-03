#[doc = "Register `L1_ICACHE0_PRELOAD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_ICACHE0_PRELOAD_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable preload operation on L1-ICache0. It will be cleared by hardware automatically after preload operation is done."]
    #[inline(always)]
    pub fn l1_icache0_preload_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to indicate whether preload operation is finished or not. 0: not finished. 1: finished."]
    #[inline(always)]
    pub fn l1_icache0_preload_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to configure the direction of preload operation. 0: ascending, 1: descending."]
    #[inline(always)]
    pub fn l1_icache0_preload_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:6 - The bit is used to set the gid of l1 icache0 preload."]
    #[inline(always)]
    pub fn l1_icache0_preload_rgid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bit 7 - The bit is used to configure the mode of l1 icache0 preload, 0: load data from next level memory, 1: not load data from next level memory."]
    #[inline(always)]
    pub fn l1_icache0_preload_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to enable preload operation on L1-ICache0. It will be cleared by hardware automatically after preload operation is done."]
    #[inline(always)]
    pub fn l1_icache0_preload_ena(&mut self) -> crate::BitWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 2 - The bit is used to configure the direction of preload operation. 0: ascending, 1: descending."]
    #[inline(always)]
    pub fn l1_icache0_preload_order(
        &mut self,
    ) -> crate::BitWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:6 - The bit is used to set the gid of l1 icache0 preload."]
    #[inline(always)]
    pub fn l1_icache0_preload_rgid(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC, 4>>::new(self, 3)
    }
    #[doc = "Bit 7 - The bit is used to configure the mode of l1 icache0 preload, 0: load data from next level memory, 1: not load data from next level memory."]
    #[inline(always)]
    pub fn l1_icache0_preload_mode(
        &mut self,
    ) -> crate::BitWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE0_PRELOAD_CTRL_SPEC>>::new(self, 7)
    }
}
#[doc = "`L1_ICACHE0_PRELOAD_CTRL` register"]
pub struct L1_ICACHE0_PRELOAD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE0_PRELOAD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
