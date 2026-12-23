use sabigit::{actions::*, integrations::*, security::*, util::sha256_bytes};
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf},process::Command};
type Rows=Vec<Value>;
fn row(r:&mut Rows,f:&str,n:u8,name:&str,pass:bool){r.push(json!({"family":f,"number":n,"name":name,"passed":pass}));}
fn write(p:&Path,s:impl AsRef<[u8]>){fs::write(p,s).unwrap();}
fn git(p:&Path,args:&[&str])->String{let o=Command::new("git").arg("-C").arg(p).args(args).output().unwrap(); assert!(o.status.success(),"{:?}: {}",args,String::from_utf8_lossy(&o.stderr));String::from_utf8_lossy(&o.stdout).trim().to_owned()}
fn init(p:&Path){fs::create_dir_all(p).unwrap(); git(p,&["init","-b","main"]);git(p,&["config","user.name","Sabiparche"]);git(p,&["config","user.email","sabiparche@localhost"]);git(p,&["config","core.autocrlf","false"]);}
fn commit(p:&Path,msg:&str)->String{git(p,&["add","--all"]);git(p,&["commit","-m",msg]);git(p,&["rev-parse","HEAD"])}
fn status(p:&Path)->String{format!("{}|{}|{}|{}",git(p,&["rev-parse","HEAD"]),git(p,&["status","--porcelain=v2"]),git(p,&["ls-files","--stage"]),git(p,&["for-each-ref","refs/heads","--format=%(refname):%(objectname)"]))}
fn wf()->ActionWorkflowSpec{ActionWorkflowSpec{workflow_path:".github/workflows/test.yml".into(),action_ref:format!("example/action@{}","a".repeat(40)),events:vec![ActionEvent::PullRequest,ActionEvent::Push,ActionEvent::MergeGroup],permissions:ActionPermissions{contents:"read".into(),checks:"write".into(),pull_requests:"write".into(),actions:"read".into(),attestations:None,id_token:None},patch_path:"casos/patch.json".into()}}
fn workflow(r:&mut Rows,root:&Path){let f="workflow";fs::create_dir_all(root).unwrap();let base=WorkflowGateRequest{root:root.into(),workflow:wf(),audit_policy:WorkflowAuditPolicy::default()};let a=install_causal_workflow_gate(&base).unwrap();let s=fs::read_to_string(&a.workflow_path).unwrap();row(r,f,1,"valid-workflow",a.audit.accepted&&a.workflow_sha256==sha256_bytes(s.as_bytes()));
let mut q=base.clone();q.workflow.events.retain(|e|*e!=ActionEvent::MergeGroup);row(r,f,2,"missing-merge-group",install_causal_workflow_gate(&q).is_err());
q=base.clone();q.workflow.action_ref="example/action@main".into();row(r,f,3,"mutable-action",install_causal_workflow_gate(&q).is_err());
q=base.clone();q.workflow.action_ref="example/action@abcdef".into();row(r,f,4,"short-action-sha",install_causal_workflow_gate(&q).is_err());
row(r,f,5,"pull-request-target",!audit_workflow_text(&s.replace("  pull_request:","  pull_request_target:"),&base.audit_policy).unwrap().accepted);
q=base.clone();q.workflow.permissions.contents="write".into();row(r,f,6,"excessive-permissions",install_causal_workflow_gate(&q).is_err());
q=base.clone();q.workflow.patch_path="".into();row(r,f,7,"empty-patch-path",install_causal_workflow_gate(&q).is_err());
q=base.clone();q.workflow.workflow_path="../outside.yml".into();row(r,f,8,"workflow-path-traversal",install_causal_workflow_gate(&q).is_err()&&!root.parent().unwrap().join("outside.yml").exists());
q=base.clone();q.workflow.workflow_path=root.join("absolute.yml");row(r,f,9,"absolute-workflow-path",install_causal_workflow_gate(&q).is_err()&&!root.join("absolute.yml").exists());
q=base.clone();q.workflow.events.push(ActionEvent::MergeGroup);row(r,f,10,"duplicate-events-normalized",generate_workflow(&q.workflow).unwrap().matches("  merge_group:\n").count()==1);
row(r,f,11,"deterministic-output",generate_workflow(&base.workflow).unwrap()==generate_workflow(&base.workflow).unwrap());
q=base.clone();q.workflow.action_ref="invalid".into();row(r,f,12,"invalid-action-reference",install_causal_workflow_gate(&q).is_err());
q=base.clone();q.workflow.events.clear();row(r,f,13,"empty-events",install_causal_workflow_gate(&q).is_err());
q=base.clone();q.workflow.patch_path="casos/ámbito.json".into();row(r,f,14,"unicode-patch-path",generate_workflow(&q.workflow).unwrap().contains("ámbito.json"));
let b=install_causal_workflow_gate(&base).unwrap();row(r,f,15,"idempotent-regeneration",a.workflow_sha256==b.workflow_sha256&&fs::read_to_string(&a.workflow_path).unwrap()==s);}
fn sec_check(p:&Path,txt:&str)->Vec<SecretFinding>{write(p,txt);scan_secrets(&[p.into()]).unwrap()}
fn security(r:&mut Rows,root:&Path){let f="security";fs::create_dir_all(root).unwrap();let p=root.join("fixture.txt"); let fake=format!("{}{}","ghp_","X".repeat(30));let fake2=format!("{}{}","ghp_","Y".repeat(30));let v=sec_check(&p,"fn greet() {}");row(r,f,1,"known-safe-file",v.is_empty());
let v=sec_check(&p,&fake); row(r,f,2,"single-github-token",v.len()==1&&!v[0].redacted_preview.contains(&fake)&&!redact_secrets(&fake,&v).unwrap().contains(&fake));
let v=sec_check(&p,&format!("{fake}\n{fake2}"));row(r,f,3,"multiple-github-tokens",v.len()==2&&v[0].evidence_hash!=v[1].evidence_hash);
row(r,f,4,"prefix-without-token",sec_check(&p,"ghp_").is_empty());
row(r,f,5,"split-token-lines",sec_check(&p,"ghp_XXXXXXXXXX\nXXXXXXXXXXXXXXXXXXXX").is_empty());
row(r,f,6,"token-inside-comment",sec_check(&p,&format!("// {fake}")).len()==1);
row(r,f,7,"token-inside-json",sec_check(&p,&json!({"sample":fake}).to_string()).len()==1);
row(r,f,8,"empty-file",sec_check(&p,"").is_empty());
row(r,f,9,"missing-input-file",scan_secrets(&[root.join("missing")]).is_err());
let s=generate_workflow(&wf()).unwrap();
let unsafe_s=s.replace("  pull_request:","  pull_request_target:").replace("permissions:\n","permissions: write-all\n").replace(&"a".repeat(40),"main");let bad=audit_workflow_text(&unsafe_s,&WorkflowAuditPolicy::default()).unwrap();row(r,f,10,"unsafe-workflow",!bad.accepted&&bad.findings.len()>=3);
row(r,f,11,"safe-workflow",audit_workflow_text(&s,&WorkflowAuditPolicy::default()).unwrap().accepted);
let v=sec_check(&p,&fake);let w=sec_check(&p,&fake); row(r,f,12,"deterministic-finding-hash",v[0].evidence_hash==w[0].evidence_hash);
row(r,f,13,"duplicate-input-path",scan_secrets(&[p.clone(),p.clone()]).unwrap().len()==1);
row(r,f,14,"large-safe-text",sec_check(&p,&"clean text\n".repeat(20000)).is_empty());
row(r,f,15,"unicode-lookalike-prefix",sec_check(&p,&format!("gһp_{}","X".repeat(30))).is_empty());}
fn release(r:&mut Rows,root:&Path){let f="release";fs::create_dir_all(root).unwrap();let c=root.join("certificate.json");let m=root.join("manifest.json");write(&c,r#"{"operation_id":"fixture","result":"SyntheticTest"}"#);write(&m,r#"{"fixture":true}"#);let req=ReleaseIntegrationRequest{tag:"fixture-R652".into(),release_commit:"a".repeat(40),certificate_paths:vec![c.clone()],manifest_paths:vec![m.clone()],heavy_evidence_locations:vec![]};
let a=build_release_integration(&req).unwrap();row(r,f,1,"valid-release-plan",a.assets.len()==2&&a.assets.iter().all(|asset|asset.digest==sha256_bytes(&fs::read(&asset.source_path).unwrap())));
let mut q=req.clone();q.certificate_paths=vec![root.join("missing")];row(r,f,2,"missing-certificate",build_release_integration(&q).is_err());
q=req.clone();q.manifest_paths=vec![root.join("missing")];row(r,f,3,"missing-manifest",build_release_integration(&q).is_err());
q=req.clone();q.certificate_paths.clear();row(r,f,4,"empty-certificates",build_release_integration(&q).is_err());
q=req.clone();q.manifest_paths.clear();row(r,f,5,"empty-manifests",build_release_integration(&q).is_err());
let d=root.join("other");fs::create_dir_all(&d).unwrap();let dup=d.join("certificate.json");write(&dup,fs::read(&c).unwrap());q=req.clone();q.certificate_paths.push(dup);row(r,f,6,"duplicate-asset-names",build_release_integration(&q).is_err());
q=req.clone();q.heavy_evidence_locations=vec!["https://example.invalid/evidence".into()];row(r,f,7,"heavy-evidence-without-digest",build_release_integration(&q).is_err());
q=req.clone();q.heavy_evidence_locations=vec!["sha256:abcd@https://example.invalid/evidence".into()];row(r,f,8,"short-heavy-digest",build_release_integration(&q).is_err());
q=req.clone();q.tag.clear();row(r,f,9,"empty-tag",build_release_integration(&q).is_err());
q=req.clone();q.release_commit="invalid".into();row(r,f,10,"invalid-release-commit",build_release_integration(&q).is_err());
row(r,f,11,"deterministic-evidence-hash",a.evidence_hash==build_release_integration(&req).unwrap().evidence_hash);
write(&c,r#"{"operation_id":"fixture2","result":"SyntheticTest"}"#);let mutated=build_release_integration(&req).unwrap();row(r,f,12,"certificate-mutation-detected",a.evidence_hash!=mutated.evidence_hash&&a.assets[0].digest!=mutated.assets[0].digest);
write(&c,"");row(r,f,13,"empty-certificate-file",build_release_integration(&req).is_err());write(&c,r#"{"operation_id":"fixture","result":"SyntheticTest"}"#);
q=req.clone();q.certificate_paths.push(c.clone());row(r,f,14,"same-path-repeated",build_release_integration(&q).is_err());
let uc=root.join("ámbito.json");write(&uc,fs::read(&c).unwrap());q=req.clone();q.certificate_paths=vec![uc];row(r,f,15,"unicode-asset-name",build_release_integration(&q).unwrap().assets.iter().any(|a|a.name=="ámbito.json"));}
fn integration_revert(r:&mut Rows,root:&Path){let repo=root.join("repo");init(&repo);let v=root.join("verify.json");write(&v,"{}");write(&repo.join("a.txt"),"base\n");write(&repo.join("b.txt"),"base\n");let base=commit(&repo,"base");let tree=git(&repo,&["rev-parse","HEAD^{tree}"]);
git(&repo,&["checkout","-b","left",&base]);write(&repo.join("a.txt"),"left\n");let left=commit(&repo,"left");
git(&repo,&["checkout","-b","right",&base]);write(&repo.join("b.txt"),"right\n");let right=commit(&repo,"right");
git(&repo,&["checkout","-b","conflict",&base]);write(&repo.join("a.txt"),"conflict\n");let conflict=commit(&repo,"conflict");
git(&repo,&["checkout","-b","delete",&base]);fs::remove_file(repo.join("a.txt")).unwrap();let del=commit(&repo,"delete");
git(&repo,&["checkout","-b","rename",&base]);git(&repo,&["mv","a.txt","renamed.txt"]);let rename=commit(&repo,"rename");git(&repo,&["checkout","right"]);
let foreign=root.join("foreign");init(&foreign);write(&foreign.join("x"),"foreign");let foreign_sha=commit(&foreign,"foreign");
let f="integration";let req=SyntheticPrRequest{repository_root:repo.clone(),base_sha:left.clone(),head_sha:right.clone(),verification_document:v.clone()};let before=status(&repo);let pos=build_synthetic_pr_plan(&req).unwrap();let independent=git(&repo,&["merge-tree","--write-tree",&left,&right]);row(r,f,1,"clean-integration",pos.synthetic_tree==independent);
let mut q=req.clone();q.head_sha=conflict;row(r,f,2,"content-conflict",build_synthetic_pr_plan(&q).is_err());
q=req.clone();q.base_sha="x".into();row(r,f,3,"invalid-base-sha",build_synthetic_pr_plan(&q).is_err());
q=req.clone();q.head_sha="z".into();row(r,f,4,"invalid-head-sha",build_synthetic_pr_plan(&q).is_err());
q=req.clone();q.head_sha="f".repeat(40);row(r,f,5,"missing-head-commit",build_synthetic_pr_plan(&q).is_err());
q=req.clone();q.repository_root=root.join("missing");row(r,f,6,"missing-repository",build_synthetic_pr_plan(&q).is_err());
q=req.clone();q.verification_document=root.join("missing");row(r,f,7,"missing-verification-document",build_synthetic_pr_plan(&q).is_err());
q=req.clone();q.head_sha=left.clone();row(r,f,8,"same-commit",build_synthetic_pr_plan(&q).unwrap().synthetic_tree==git(&repo,&["rev-parse",&format!("{left}^{{tree}}")]));
row(r,f,9,"deterministic-evidence",pos.evidence_hash==build_synthetic_pr_plan(&req).unwrap().evidence_hash);
q=req.clone();q.head_sha=del;row(r,f,10,"delete-edit-conflict",build_synthetic_pr_plan(&q).is_err());
q=req.clone();q.head_sha=rename;let got=build_synthetic_pr_plan(&q);let direct=Command::new("git").arg("-C").arg(&repo).args(["merge-tree","--write-tree",&q.base_sha,&q.head_sha]).output().unwrap();row(r,f,11,"rename-edit-behavior",got.is_ok()==direct.status.success()&&got.ok().map(|x|x.synthetic_tree)==if direct.status.success(){Some(String::from_utf8_lossy(&direct.stdout).trim().to_owned())}else{None});
q=req.clone();q.head_sha=foreign_sha;row(r,f,12,"foreign-commit",build_synthetic_pr_plan(&q).is_err());
write(&repo.join("untracked.txt"),"preserve");let dirty=status(&repo);row(r,f,13,"dirty-repository-isolated",build_synthetic_pr_plan(&req).unwrap().synthetic_tree==pos.synthetic_tree&&status(&repo)==dirty);fs::remove_file(repo.join("untracked.txt")).unwrap();
row(r,f,14,"source-repository-unchanged",status(&repo)==before);
q=req.clone();q.base_sha=left.to_uppercase();q.head_sha=right.to_uppercase();row(r,f,15,"uppercase-sha-normalization",build_synthetic_pr_plan(&q).is_ok_and(|x|x.synthetic_tree==pos.synthetic_tree));
let f="revert";let req=VerifiedRevertRequest{repository:"fixture".into(),repository_root:Some(repo.clone()),operation_id:"R652-fixture".into(),base_commit:left.clone(),target_commit:left.clone(),expected_restored_tree:tree.clone(),verification_document:v.clone()};let before=status(&repo);let p=build_verified_revert_plan(&req).unwrap();row(r,f,1,"valid-revert",p.observed_restored_tree==tree);
let mut q=req.clone();q.expected_restored_tree="0".repeat(40);row(r,f,2,"fake-expected-tree",build_verified_revert_plan(&q).is_err());
q=req.clone();q.base_commit="invalid".into();row(r,f,3,"invalid-base-sha",build_verified_revert_plan(&q).is_err());
q=req.clone();q.target_commit="invalid".into();row(r,f,4,"invalid-target-sha",build_verified_revert_plan(&q).is_err());
q=req.clone();q.target_commit="f".repeat(40);row(r,f,5,"missing-target-commit",build_verified_revert_plan(&q).is_err());
q=req.clone();q.repository_root=Some(root.join("missing"));row(r,f,6,"missing-repository",build_verified_revert_plan(&q).is_err());
q=req.clone();q.verification_document=root.join("missing");row(r,f,7,"missing-verification-document",build_verified_revert_plan(&q).is_err());
q=req.clone();q.operation_id.clear();row(r,f,8,"empty-operation-id",build_verified_revert_plan(&q).is_err());
q=req.clone();q.repository.clear();row(r,f,9,"empty-repository-name",build_verified_revert_plan(&q).is_err());
row(r,f,10,"deterministic-evidence",p.evidence_hash==build_verified_revert_plan(&req).unwrap().evidence_hash);
write(&repo.join("untracked.txt"),"preserve");let dirty=status(&repo);row(r,f,11,"dirty-repository-isolated",build_verified_revert_plan(&req).unwrap().observed_restored_tree==tree&&status(&repo)==dirty);fs::remove_file(repo.join("untracked.txt")).unwrap();
q=req.clone();q.base_commit=base.clone();q.target_commit=base.clone();q.expected_restored_tree="4b825dc642cb6eb9a060e54bf8d69288fbee4904".into();
row(r,f,12,"root-commit-revert",build_verified_revert_plan(&q).is_ok_and(|x|x.observed_restored_tree==q.expected_restored_tree));
q=req.clone();q.expected_restored_tree=tree.to_uppercase();row(r,f,13,"uppercase-tree-hash",build_verified_revert_plan(&q).is_ok_and(|x|x.observed_restored_tree==tree));
q=req.clone();q.expected_restored_tree="a".repeat(65);row(r,f,14,"oversized-tree-hash",build_verified_revert_plan(&q).is_err());
row(r,f,15,"source-repository-unchanged",status(&repo)==before);}
fn main(){let root=PathBuf::from(std::env::args().nth(1).unwrap());fs::create_dir_all(&root).unwrap();let mut r=vec![];workflow(&mut r,&root.join("workflow"));security(&mut r,&root.join("security"));release(&mut r,&root.join("release"));integration_revert(&mut r,&root.join("git"));println!("{}",serde_json::to_string_pretty(&r).unwrap());}

