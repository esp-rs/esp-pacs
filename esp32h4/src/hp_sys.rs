#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - External device encryption/decryption configuration register"]
    #[inline(always)]
    pub const fn external_device_encrypt_decrypt_control(
        self,
    ) -> EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL {
        unsafe {
            <EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL>::from_ptr(self.ptr.wrapping_add(0).cast())
        }
    }
    #[doc = "0x04 - HP memory usage configuration register"]
    #[inline(always)]
    pub const fn sram_usage_conf(self) -> SRAM_USAGE_CONF {
        unsafe { <SRAM_USAGE_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - HP anti-DPA security configuration register"]
    #[inline(always)]
    pub const fn sec_dpa_conf(self) -> SEC_DPA_CONF {
        unsafe { <SEC_DPA_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - CPU_PERI_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn cpu_peri_timeout_conf(self) -> CPU_PERI_TIMEOUT_CONF {
        unsafe { <CPU_PERI_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - CPU_PERI_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn cpu_peri_timeout_addr(self) -> CPU_PERI_TIMEOUT_ADDR {
        unsafe { <CPU_PERI_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - CPU_PERI_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn cpu_peri_timeout_uid(self) -> CPU_PERI_TIMEOUT_UID {
        unsafe { <CPU_PERI_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - HP_PERI_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn hp_peri_timeout_conf(self) -> HP_PERI_TIMEOUT_CONF {
        unsafe { <HP_PERI_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - HP_PERI_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn hp_peri_timeout_addr(self) -> HP_PERI_TIMEOUT_ADDR {
        unsafe { <HP_PERI_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - HP_PERI_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn hp_peri_timeout_uid(self) -> HP_PERI_TIMEOUT_UID {
        unsafe { <HP_PERI_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x30 - SDIO Control configuration register"]
    #[inline(always)]
    pub const fn sdio_ctrl(self) -> SDIO_CTRL {
        unsafe { <SDIO_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x38 - ROM-Table lock register"]
    #[inline(always)]
    pub const fn rom_table_lock(self) -> ROM_TABLE_LOCK {
        unsafe { <ROM_TABLE_LOCK>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - ROM-Table register"]
    #[inline(always)]
    pub const fn rom_table(self) -> ROM_TABLE {
        unsafe { <ROM_TABLE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Core Debug RunStall configurion register"]
    #[inline(always)]
    pub const fn core_debug_runstall_conf(self) -> CORE_DEBUG_RUNSTALL_CONF {
        unsafe { <CORE_DEBUG_RUNSTALL_CONF>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - MEM_TEST configuration register"]
    #[inline(always)]
    pub const fn mem_test_conf(self) -> MEM_TEST_CONF {
        unsafe { <MEM_TEST_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x70 - reserved"]
    #[inline(always)]
    pub const fn sprom_ctrl(self) -> SPROM_CTRL {
        unsafe { <SPROM_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - reserved"]
    #[inline(always)]
    pub const fn spram_ctrl(self) -> SPRAM_CTRL {
        unsafe { <SPRAM_CTRL>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - reserved"]
    #[inline(always)]
    pub const fn sprf_ctrl(self) -> SPRF_CTRL {
        unsafe { <SPRF_CTRL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - reserved"]
    #[inline(always)]
    pub const fn sdprf_ctrl(self) -> SDPRF_CTRL {
        unsafe { <SDPRF_CTRL>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - reserved"]
    #[inline(always)]
    pub const fn bitscrambler_peri_sel(self) -> BITSCRAMBLER_PERI_SEL {
        unsafe { <BITSCRAMBLER_PERI_SEL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - reserved"]
    #[inline(always)]
    pub const fn appcpu_boot_addr(self) -> APPCPU_BOOT_ADDR {
        unsafe { <APPCPU_BOOT_ADDR>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - AXI mst priority configuration register"]
    #[inline(always)]
    pub const fn axi_mst_pri(self) -> AXI_MST_PRI {
        unsafe { <AXI_MST_PRI>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x90 - CPU Peripherals PMS configuration register"]
    #[inline(always)]
    pub const fn cpu_peri_pms_conf(self) -> CPU_PERI_PMS_CONF {
        unsafe { <CPU_PERI_PMS_CONF>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - CPU Peripherals PMS exception info record register"]
    #[inline(always)]
    pub const fn cpu_peri_pms_exception_info(self) -> CPU_PERI_PMS_EXCEPTION_INFO {
        unsafe { <CPU_PERI_PMS_EXCEPTION_INFO>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - HP Peripherals PMS configuration register"]
    #[inline(always)]
    pub const fn hp_peri_pms_conf(self) -> HP_PERI_PMS_CONF {
        unsafe { <HP_PERI_PMS_CONF>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - HP Peripherals PMS exception info record register"]
    #[inline(always)]
    pub const fn hp_peri_pms_exception_info(self) -> HP_PERI_PMS_EXCEPTION_INFO {
        unsafe { <HP_PERI_PMS_EXCEPTION_INFO>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - MODEM Peripherals PMS configuration register"]
    #[inline(always)]
    pub const fn modem_peri_pms_conf(self) -> MODEM_PERI_PMS_CONF {
        unsafe { <MODEM_PERI_PMS_CONF>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - MODEM Peripherals PMS exception info record register"]
    #[inline(always)]
    pub const fn modem_peri_pms_exception_info(self) -> MODEM_PERI_PMS_EXCEPTION_INFO {
        unsafe { <MODEM_PERI_PMS_EXCEPTION_INFO>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn peri_pms_int_en(self) -> PERI_PMS_INT_EN {
        unsafe { <PERI_PMS_INT_EN>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xb0 - NA"]
    #[inline(always)]
    pub const fn probea_ctrl(self) -> PROBEA_CTRL {
        unsafe { <PROBEA_CTRL>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - NA"]
    #[inline(always)]
    pub const fn probeb_ctrl(self) -> PROBEB_CTRL {
        unsafe { <PROBEB_CTRL>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - NA"]
    #[inline(always)]
    pub const fn probe_out(self) -> PROBE_OUT {
        unsafe { <PROBE_OUT>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xc0 - NA"]
    #[inline(always)]
    pub const fn cpu_wakeup_event(self) -> CPU_WAKEUP_EVENT {
        unsafe { <CPU_WAKEUP_EVENT>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - NA"]
    #[inline(always)]
    pub const fn mem_clk_force_on(self) -> MEM_CLK_FORCE_ON {
        unsafe { <MEM_CLK_FORCE_ON>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0x3dc - ID register"]
    #[inline(always)]
    pub const fn id(self) -> ID {
        unsafe { <ID>::from_ptr(self.ptr.wrapping_add(988).cast()) }
    }
    #[doc = "0x3e0 - redcy eco register."]
    #[inline(always)]
    pub const fn rnd_eco(self) -> RND_ECO {
        unsafe { <RND_ECO>::from_ptr(self.ptr.wrapping_add(992).cast()) }
    }
    #[doc = "0x3e4 - redcy eco low register."]
    #[inline(always)]
    pub const fn rnd_eco_low(self) -> RND_ECO_LOW {
        unsafe { <RND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(996).cast()) }
    }
    #[doc = "0x3e8 - redcy eco high register."]
    #[inline(always)]
    pub const fn rnd_eco_high(self) -> RND_ECO_HIGH {
        unsafe { <RND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(1000).cast()) }
    }
    #[doc = "0x3f0 - PCR clock gating configure register"]
    #[inline(always)]
    pub const fn rst_en(self) -> RST_EN {
        unsafe { <RST_EN>::from_ptr(self.ptr.wrapping_add(1008).cast()) }
    }
    #[doc = "0x3f4 - HP-SYSTEM debug register"]
    #[inline(always)]
    pub const fn debug(self) -> DEBUG {
        unsafe { <DEBUG>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3f8 - HP-SYSTEM clock gating configure register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Date control and version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "External device encryption/decryption configuration register\n\nRead-write, reset value `0`. Fields: [`R`](external_device_encrypt_decrypt_control::R), [`W`](external_device_encrypt_decrypt_control::W)."]
pub type EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL = crate::Reg<
    external_device_encrypt_decrypt_control::EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_SPEC,
>;
#[doc = "External device encryption/decryption configuration register"]
pub mod external_device_encrypt_decrypt_control;
#[doc = "HP memory usage configuration register\n\nRead-write, reset value `0`. Fields: [`R`](sram_usage_conf::R), [`W`](sram_usage_conf::W)."]
pub type SRAM_USAGE_CONF = crate::Reg<sram_usage_conf::SRAM_USAGE_CONF_SPEC>;
#[doc = "HP memory usage configuration register"]
pub mod sram_usage_conf;
#[doc = "HP anti-DPA security configuration register\n\nRead-only, reset value `0`. Fields: [`R`](sec_dpa_conf::R)."]
pub type SEC_DPA_CONF = crate::Reg<sec_dpa_conf::SEC_DPA_CONF_SPEC>;
#[doc = "HP anti-DPA security configuration register"]
pub mod sec_dpa_conf;
#[doc = "CPU_PERI_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](cpu_peri_timeout_conf::R), [`W`](cpu_peri_timeout_conf::W)."]
pub type CPU_PERI_TIMEOUT_CONF = crate::Reg<cpu_peri_timeout_conf::CPU_PERI_TIMEOUT_CONF_SPEC>;
#[doc = "CPU_PERI_TIMEOUT configuration register"]
pub mod cpu_peri_timeout_conf;
#[doc = "CPU_PERI_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri_timeout_addr::R)."]
pub type CPU_PERI_TIMEOUT_ADDR = crate::Reg<cpu_peri_timeout_addr::CPU_PERI_TIMEOUT_ADDR_SPEC>;
#[doc = "CPU_PERI_TIMEOUT_ADDR register"]
pub mod cpu_peri_timeout_addr;
#[doc = "CPU_PERI_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri_timeout_uid::R)."]
pub type CPU_PERI_TIMEOUT_UID = crate::Reg<cpu_peri_timeout_uid::CPU_PERI_TIMEOUT_UID_SPEC>;
#[doc = "CPU_PERI_TIMEOUT_UID register"]
pub mod cpu_peri_timeout_uid;
#[doc = "HP_PERI_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](hp_peri_timeout_conf::R), [`W`](hp_peri_timeout_conf::W)."]
pub type HP_PERI_TIMEOUT_CONF = crate::Reg<hp_peri_timeout_conf::HP_PERI_TIMEOUT_CONF_SPEC>;
#[doc = "HP_PERI_TIMEOUT configuration register"]
pub mod hp_peri_timeout_conf;
#[doc = "HP_PERI_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](hp_peri_timeout_addr::R)."]
pub type HP_PERI_TIMEOUT_ADDR = crate::Reg<hp_peri_timeout_addr::HP_PERI_TIMEOUT_ADDR_SPEC>;
#[doc = "HP_PERI_TIMEOUT_ADDR register"]
pub mod hp_peri_timeout_addr;
#[doc = "HP_PERI_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](hp_peri_timeout_uid::R)."]
pub type HP_PERI_TIMEOUT_UID = crate::Reg<hp_peri_timeout_uid::HP_PERI_TIMEOUT_UID_SPEC>;
#[doc = "HP_PERI_TIMEOUT_UID register"]
pub mod hp_peri_timeout_uid;
#[doc = "SDIO Control configuration register\n\nRead-write, reset value `0x03`. Fields: [`R`](sdio_ctrl::R), [`W`](sdio_ctrl::W)."]
pub type SDIO_CTRL = crate::Reg<sdio_ctrl::SDIO_CTRL_SPEC>;
#[doc = "SDIO Control configuration register"]
pub mod sdio_ctrl;
#[doc = "ROM-Table lock register\n\nRead-write, reset value `0`. Fields: [`R`](rom_table_lock::R), [`W`](rom_table_lock::W)."]
pub type ROM_TABLE_LOCK = crate::Reg<rom_table_lock::ROM_TABLE_LOCK_SPEC>;
#[doc = "ROM-Table lock register"]
pub mod rom_table_lock;
#[doc = "ROM-Table register\n\nRead-write, reset value `0`. Fields: [`R`](rom_table::R), [`W`](rom_table::W)."]
pub type ROM_TABLE = crate::Reg<rom_table::ROM_TABLE_SPEC>;
#[doc = "ROM-Table register"]
pub mod rom_table;
#[doc = "Core Debug RunStall configurion register\n\nRead-write, reset value `0`. Fields: [`R`](core_debug_runstall_conf::R), [`W`](core_debug_runstall_conf::W)."]
pub type CORE_DEBUG_RUNSTALL_CONF =
    crate::Reg<core_debug_runstall_conf::CORE_DEBUG_RUNSTALL_CONF_SPEC>;
#[doc = "Core Debug RunStall configurion register"]
pub mod core_debug_runstall_conf;
#[doc = "MEM_TEST configuration register\n\nRead-write, reset value `0x20`. Fields: [`R`](mem_test_conf::R), [`W`](mem_test_conf::W)."]
pub type MEM_TEST_CONF = crate::Reg<mem_test_conf::MEM_TEST_CONF_SPEC>;
#[doc = "MEM_TEST configuration register"]
pub mod mem_test_conf;
#[doc = "reserved\n\nRead-write, reset value `0x50`. Fields: [`R`](sprom_ctrl::R), [`W`](sprom_ctrl::W)."]
pub type SPROM_CTRL = crate::Reg<sprom_ctrl::SPROM_CTRL_SPEC>;
#[doc = "reserved"]
pub mod sprom_ctrl;
#[doc = "reserved\n\nRead-write, reset value `0x2850`. Fields: [`R`](spram_ctrl::R), [`W`](spram_ctrl::W)."]
pub type SPRAM_CTRL = crate::Reg<spram_ctrl::SPRAM_CTRL_SPEC>;
#[doc = "reserved"]
pub mod spram_ctrl;
#[doc = "reserved\n\nRead-write, reset value `0x2850`. Fields: [`R`](sprf_ctrl::R), [`W`](sprf_ctrl::W)."]
pub type SPRF_CTRL = crate::Reg<sprf_ctrl::SPRF_CTRL_SPEC>;
#[doc = "reserved"]
pub mod sprf_ctrl;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sdprf_ctrl::R)."]
pub type SDPRF_CTRL = crate::Reg<sdprf_ctrl::SDPRF_CTRL_SPEC>;
#[doc = "reserved"]
pub mod sdprf_ctrl;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](bitscrambler_peri_sel::R), [`W`](bitscrambler_peri_sel::W)."]
pub type BITSCRAMBLER_PERI_SEL = crate::Reg<bitscrambler_peri_sel::BITSCRAMBLER_PERI_SEL_SPEC>;
#[doc = "reserved"]
pub mod bitscrambler_peri_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](appcpu_boot_addr::R), [`W`](appcpu_boot_addr::W)."]
pub type APPCPU_BOOT_ADDR = crate::Reg<appcpu_boot_addr::APPCPU_BOOT_ADDR_SPEC>;
#[doc = "reserved"]
pub mod appcpu_boot_addr;
#[doc = "AXI mst priority configuration register\n\nRead-write, reset value `0`. Fields: [`R`](axi_mst_pri::R), [`W`](axi_mst_pri::W)."]
pub type AXI_MST_PRI = crate::Reg<axi_mst_pri::AXI_MST_PRI_SPEC>;
#[doc = "AXI mst priority configuration register"]
pub mod axi_mst_pri;
#[doc = "CPU Peripherals PMS configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](cpu_peri_pms_conf::W)."]
pub type CPU_PERI_PMS_CONF = crate::Reg<cpu_peri_pms_conf::CPU_PERI_PMS_CONF_SPEC>;
#[doc = "CPU Peripherals PMS configuration register"]
pub mod cpu_peri_pms_conf;
#[doc = "CPU Peripherals PMS exception info record register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri_pms_exception_info::R)."]
pub type CPU_PERI_PMS_EXCEPTION_INFO =
    crate::Reg<cpu_peri_pms_exception_info::CPU_PERI_PMS_EXCEPTION_INFO_SPEC>;
#[doc = "CPU Peripherals PMS exception info record register"]
pub mod cpu_peri_pms_exception_info;
#[doc = "HP Peripherals PMS configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](hp_peri_pms_conf::W)."]
pub type HP_PERI_PMS_CONF = crate::Reg<hp_peri_pms_conf::HP_PERI_PMS_CONF_SPEC>;
#[doc = "HP Peripherals PMS configuration register"]
pub mod hp_peri_pms_conf;
#[doc = "HP Peripherals PMS exception info record register\n\nRead-only, reset value `0`. Fields: [`R`](hp_peri_pms_exception_info::R)."]
pub type HP_PERI_PMS_EXCEPTION_INFO =
    crate::Reg<hp_peri_pms_exception_info::HP_PERI_PMS_EXCEPTION_INFO_SPEC>;
#[doc = "HP Peripherals PMS exception info record register"]
pub mod hp_peri_pms_exception_info;
#[doc = "MODEM Peripherals PMS configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](modem_peri_pms_conf::W)."]
pub type MODEM_PERI_PMS_CONF = crate::Reg<modem_peri_pms_conf::MODEM_PERI_PMS_CONF_SPEC>;
#[doc = "MODEM Peripherals PMS configuration register"]
pub mod modem_peri_pms_conf;
#[doc = "MODEM Peripherals PMS exception info record register\n\nRead-only, reset value `0`. Fields: [`R`](modem_peri_pms_exception_info::R)."]
pub type MODEM_PERI_PMS_EXCEPTION_INFO =
    crate::Reg<modem_peri_pms_exception_info::MODEM_PERI_PMS_EXCEPTION_INFO_SPEC>;
#[doc = "MODEM Peripherals PMS exception info record register"]
pub mod modem_peri_pms_exception_info;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](peri_pms_int_en::R), [`W`](peri_pms_int_en::W)."]
pub type PERI_PMS_INT_EN = crate::Reg<peri_pms_int_en::PERI_PMS_INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod peri_pms_int_en;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](probea_ctrl::R), [`W`](probea_ctrl::W)."]
pub type PROBEA_CTRL = crate::Reg<probea_ctrl::PROBEA_CTRL_SPEC>;
#[doc = "NA"]
pub mod probea_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](probeb_ctrl::R), [`W`](probeb_ctrl::W)."]
pub type PROBEB_CTRL = crate::Reg<probeb_ctrl::PROBEB_CTRL_SPEC>;
#[doc = "NA"]
pub mod probeb_ctrl;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](probe_out::R)."]
pub type PROBE_OUT = crate::Reg<probe_out::PROBE_OUT_SPEC>;
#[doc = "NA"]
pub mod probe_out;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cpu_wakeup_event::R), [`W`](cpu_wakeup_event::W)."]
pub type CPU_WAKEUP_EVENT = crate::Reg<cpu_wakeup_event::CPU_WAKEUP_EVENT_SPEC>;
#[doc = "NA"]
pub mod cpu_wakeup_event;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](mem_clk_force_on::R), [`W`](mem_clk_force_on::W)."]
pub type MEM_CLK_FORCE_ON = crate::Reg<mem_clk_force_on::MEM_CLK_FORCE_ON_SPEC>;
#[doc = "NA"]
pub mod mem_clk_force_on;
#[doc = "ID register\n\nRead-only, reset value `0`. Fields: [`R`](id::R)."]
pub type ID = crate::Reg<id::ID_SPEC>;
#[doc = "ID register"]
pub mod id;
#[doc = "redcy eco register.\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco::R), [`W`](rnd_eco::W)."]
pub type RND_ECO = crate::Reg<rnd_eco::RND_ECO_SPEC>;
#[doc = "redcy eco register."]
pub mod rnd_eco;
#[doc = "redcy eco low register.\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_low::R), [`W`](rnd_eco_low::W)."]
pub type RND_ECO_LOW = crate::Reg<rnd_eco_low::RND_ECO_LOW_SPEC>;
#[doc = "redcy eco low register."]
pub mod rnd_eco_low;
#[doc = "redcy eco high register.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rnd_eco_high::R), [`W`](rnd_eco_high::W)."]
pub type RND_ECO_HIGH = crate::Reg<rnd_eco_high::RND_ECO_HIGH_SPEC>;
#[doc = "redcy eco high register."]
pub mod rnd_eco_high;
#[doc = "PCR clock gating configure register\n\nRead-write, reset value `0`. Fields: [`R`](rst_en::R), [`W`](rst_en::W)."]
pub type RST_EN = crate::Reg<rst_en::RST_EN_SPEC>;
#[doc = "PCR clock gating configure register"]
pub mod rst_en;
#[doc = "HP-SYSTEM debug register\n\nRead-write, reset value `0x01`. Fields: [`R`](debug::R), [`W`](debug::W)."]
pub type DEBUG = crate::Reg<debug::DEBUG_SPEC>;
#[doc = "HP-SYSTEM debug register"]
pub mod debug;
#[doc = "HP-SYSTEM clock gating configure register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "HP-SYSTEM clock gating configure register"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};
