#[doc = "Register `SAR_MEM_WR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_MEM_WR_CTRL` writer"]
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
    #[doc = "Bits 0:10"]
    #[inline(always)]
    pub fn mem_wr_addr_init(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:21"]
    #[inline(always)]
    pub fn mem_wr_addr_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10"]
    #[inline(always)]
    pub fn mem_wr_addr_init(&mut self) -> crate::FieldWriter<'_, SAR_MEM_WR_CTRL_SPEC, 11, u16> {
        <crate::FieldWriter<'_, SAR_MEM_WR_CTRL_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:21"]
    #[inline(always)]
    pub fn mem_wr_addr_size(&mut self) -> crate::FieldWriter<'_, SAR_MEM_WR_CTRL_SPEC, 11, u16> {
        <crate::FieldWriter<'_, SAR_MEM_WR_CTRL_SPEC, 11, u16>>::new(self, 11)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn rtc_mem_wr_offst_clr(&mut self) -> crate::BitWriter<'_, SAR_MEM_WR_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_MEM_WR_CTRL_SPEC>>::new(self, 22)
    }
}
#[doc = "`SAR_MEM_WR_CTRL` register"]
pub struct SAR_MEM_WR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SAR_MEM_WR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0010_0200;
}
